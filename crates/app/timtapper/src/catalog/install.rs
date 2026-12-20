/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 02:33:40.480124
+ Revised: 	2026/12/20 03:06:45.627625
*/

//! Installing the bundled leader list at start. The order is settled, and each step is safe to be cut off before the
//! next:
//!
//! 1. The resync flag and the check's time are written first (`mark`). If that write is refused while the catalogue
//!    has leaders, nothing is installed this start: storage can't remember the install, so a reinstall would undo the
//!    online names at every start.
//! 2. The list is installed and kept.
//! 3. The stamp is written last, and only after a keep that succeeded. A refused stamp means the next start installs
//!    again, with the resync flag still set.
//!
//! A kill between two steps leaves at worst one extra install at the next start, and the resync flag makes the next
//! check fetch every leader online again. A failed install or keep with leaders in the catalogue doesn't stop the
//! start: the person still reaches their events and can export a backup, and is told the change isn't kept. A refused
//! mark with leaders in the catalogue also goes on, with nothing installed, and is told as a setting that couldn't be
//! remembered. Only an empty catalogue, a database that can't be read, and a refused save because another tab saved
//! first (stale) stop it.

use timtapper_catalog::{Bundled, LeaderStore, Upserted, install_bundled};
use timtapper_events::StoreError;
use timtapper_prefs::{BUNDLED_LEADERS, LEADERS_CHECKED, LEADERS_RESYNC};
use timtapper_storage::SharedStore;
use timtapper_ui_shared::SettingsStore;

use super::bundled;

/// Whether the bundled list must be installed: no stamp is saved yet (a first start, or the first start after an
/// upgrade from 2.3.1 or 1.5.0), it is newer than the one saved, or the store holds no leaders at all (the browser can
/// lose the database and the settings separately). Stamps compare as text: day-only and full UTC forms both sort in
/// time order (see `timtapper_catalog::stamp_from_unix`).
#[must_use]
pub fn install_due(stamp: &str, saved: Option<&str>, leaders: usize) -> bool {
    leaders == 0
        || match saved {
            None => true,
            Some(saved) => stamp > saved,
        }
}

/// What the start's install left unsaved, when the start went on anyway (the person is told, once).
#[derive(Debug, Clone, PartialEq)]
pub enum Unsaved {
    /// The install or its keep was refused: the shell tells the person the change isn't kept.
    Change(StoreError),
    /// Nothing was installed, because the resync flag couldn't be remembered: the setting isn't saved.
    Setting,
}

/// Installs the bundled list into `store` when [`install_due`] says so (steps in the module's docs).
///
/// # Errors
/// The bundled list is broken, the database can't be read, a keep was refused because another tab saved first
/// ([`StoreError::Stale`]), or the install or its keep failed on an empty catalogue: the start can't go on without
/// leaders. Any other failure with leaders in the catalogue is returned as `Ok(Some(..))`, for the start to tell the
/// person about (a refused install or keep is logged by the code that tells it).
pub async fn install_if_due(
    store: &mut SharedStore,
    settings: &dyn SettingsStore,
) -> Result<Option<Unsaved>, StoreError> {
    let bundled = bundled().map_err(StoreError::Incompatible)?;
    let stamp = bundled.generated.clone().unwrap_or_default();
    let saved = settings.get(BUNDLED_LEADERS);
    let leaders = store.leaders()?.len();
    if !install_due(&stamp, saved.as_deref(), leaders) {
        return Ok(None);
    }
    if let Err(why) = mark(settings) {
        tracing::error!(why, leaders, "bundled leaders not marked");
        if leaders > 0 {
            return Ok(Some(Unsaved::Setting));
        }
    }
    let upserted = match install_and_keep(store, &bundled).await {
        Ok(upserted) => upserted,
        Err(error) => return unsaved_or_fatal(error, leaders),
    };
    tracing::info!(
        added = upserted.added,
        updated = upserted.updated,
        stamp = %stamp,
        "bundled leaders installed"
    );
    remember_stamp(settings, &stamp);
    Ok(None)
}

/// Installs the bundled list into `store` and keeps it.
async fn install_and_keep(store: &mut SharedStore, bundled: &Bundled) -> Result<Upserted, StoreError> {
    let upserted = install_bundled(store, bundled)?;
    store.keep().await?;
    Ok(upserted)
}

/// What a failed install means for the start: fatal on an empty catalogue or a stale tab, else returned for the start
/// to tell the person.
fn unsaved_or_fatal(error: StoreError, leaders: usize) -> Result<Option<Unsaved>, StoreError> {
    if leaders == 0 || matches!(error, StoreError::Stale) {
        return Err(error);
    }
    Ok(Some(Unsaved::Change(error)))
}

/// Writes the resync flag, then the check's time as 0 (which [`timtapper_catalog::is_due`] reads as long past). The
/// check then runs at once and syncs every leader, since the bundled list just replaced what the online check fetched.
fn mark(settings: &dyn SettingsStore) -> Result<(), String> {
    settings.set(LEADERS_RESYNC, "1")?;
    settings.set(LEADERS_CHECKED, "0")
}

/// Remembers the installed list's stamp, after its keep. A stamp that can't be written is logged: the next start
/// installs again.
fn remember_stamp(settings: &dyn SettingsStore, stamp: &str) {
    if let Err(why) = settings.set(BUNDLED_LEADERS, stamp) {
        tracing::error!(
            why,
            "bundled leaders stamp not remembered: the next start installs again"
        );
    }
}
