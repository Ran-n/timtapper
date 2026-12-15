<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 15:48:36.981408
+ Revised: 	2026/12/15 19:31:01.346036
-->

# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Settings no longer ends with a Thanks section: the credits and third-party licences are on a **Credits** page, opened from a small link in Settings › About; the fan-made notice stays in About
- The log no longer holds your account name: folders in it start from `~`, your home folder
- The Spanish and Galician win and loss letters read V and D

### Fixed

- On the web, two open tabs no longer overwrite each other's data: only one tab opens the database, the other says "Timtapper is open in another tab", and a save from a tab that is behind is refused and reported
- The bundled leader list is installed only when it is newer than the one installed before (or the data has no leaders), so corrections fetched online are no longer undone at every start
- An elevated update refuses a download folder reached through a junction or link higher up its path, instead of writing through it as administrator
- The newer-data check keeps running when a second start can't start its thread, and the elevated helper reports a log it can't set up
- A leader from the catalogue whose code, name or set text is longer than the database holds is skipped and logged, instead of being stored cut or failing the update
- A panic while the log file is being written no longer deadlocks the app: the panic's log line goes to standard error
- An update's restart that didn't happen no longer leaves two newer-data watches running; the older one ends at once
- An all-users update's elevated helper now says why it failed, and each step it survived (a copy it couldn't delete, a deletion Windows refused for the next restart), in the app's log: the helper's log lines reached nowhere before
- The elevated helper refuses to write its report through a folder that is a link or a junction, and holds the folder while it writes, so the folder can't be swapped in between the check and the write
- Windows installer: installing into a folder of your own (Downloads, say) deleted every other file in it, on any install with the 2.2.0 installer and on updates with the 2.3.0 and 2.3.1 ones; the installer now removes only the old Python app's own files, and only where that app is installed. This can't bring back files already deleted: if you installed Timtapper into a folder of your own, check it against your backups or the Recycle Bin
- A first start stopped while the database was being created no longer leaves the app refusing to open on every later start
- On the web, the back arrow on an event or Credits opened from a link goes to the events list or Settings instead of leaving the site, and a deleted or new event is always saved before the page moves on
- Android's back closes an open leader picker, delete question or event menu first, instead of leaving the screen with it open; the event menu also closes when you tap outside it
- A placement or player count that isn't a whole number is not saved and says so, instead of clearing the stored one; clearing an event's date says the date is required and keeps the old one
- Round type, best-of and the Look's mode move with the arrow keys, as one stop for Tab, and screen readers name each group; a refused entry keeps the keyboard where it was; a licence text that failed to load has a Try again button
- Changing the date of an event whose set was "Not noted" no longer fills in a set
- Leaving Settings while leaders are updating no longer stops the update
- A new event whose set couldn't be saved is not left behind half made; a refused round note no longer looks saved
- A failed read now says it couldn't read the data, not that it couldn't save a change, and a setting that couldn't be remembered says so
- Lowering a round's best-of never drops games that hold a result unless you confirmed it
- The leader picker shows the set it is filtering by, and forgets a set that is no longer in the catalogue
- Picking the same backup file again after cancelling imports it; on Android a picker that won't open says so
- Every screen works with the keyboard: event tiles, round heads and your leader are buttons, dialogs keep focus inside and close with Escape, and the focused control is outlined
- Pills and dice keep their colour on older Android phones (Android 11's WebView)
- A check for updates no longer starts another daily check beside the first, and a prerelease on one site no longer hides a newer stable version on the other
- An update cut off by closing the app leaves at most a partial file, which the next start removes; a restart into an update first stops the app's background work (asking it to end and waiting up to 1.5 seconds, as closing does), then starts the new version and the old one exits at once
- An all-users update still running after its 10-minute wait keeps its download, since it may still finish on its own; restart Timtapper later to see
- A per-user update checks its downloaded file again just before replacing the program, and refuses one changed since the check
- A restart that didn't happen after an update leaves the app running, with its daily check and newer-data watch running again
- Settings carried over from the Python app are tried again at the next start when its settings file couldn't be read
- Startup clean-up of old downloads and program copies runs in the background, so the window doesn't wait for it
- A settings file that can't be read is kept beside the new one (`settings.unreadable.json`) instead of being lost on the next save
- The Windows window always appears, even if the page is slow to draw
- A backup file larger than 50 MB is refused with a clear message, and a database from a Python version before 1.5 says to open it there first
- A backup with a leader, set or opponent code that is too long, or with more than 1000 rounds in an event, is refused with a message naming where
- An event stops at 64 rounds (the Add round button is greyed out there), so every backup the app writes can be restored; an event an older database holds with more rounds restores whole
- Leaving Settings during an update's download, or while a daily check is running, no longer stops it: the download finishes and restarts into the update, and a check still lands
- Turning the daily update check off stops its waiting timer at once instead of leaving it asleep until its day
- A per-user update's download is checked on the copy that gets installed, so a download changed after its check is refused
- Settings carried over from the Python app are tried again at the next start when one of their values couldn't be saved
- An all-users update whose administrator step never ends no longer leaves the app waiting forever (it gives up after 10 minutes), and the old program it moved aside is removed, at the next restart if it is still in use
- Settings and remembered choices are written to disk before they replace the old file, so a power cut can't leave them empty
- An update that crashed in its background thread says so in the log (with the panic's message), and any other panic is logged too; before, the crash left no line behind
- An update's new program is written to disk before the old one is moved aside, so a power cut during an update can't leave a program that was never fully written
- Settings carried over from the Python app are tried again at the next start also when a failed save couldn't record that it failed, and a value saved before a failure is kept
- Quitting wakes the update timer and the newer-data watch at once, and they no longer wake several times a second while waiting

### Security

- An all-users (administrator) update checks the release signature again in its administrator helper, and only ever replaces its own program; until you update to this version, an all-users install could be made to install another program if you said yes to a Windows administrator prompt you didn't expect, so say no to any you didn't ask for
- The signing tool's secret key is readable only by its owner on Windows too; its `verify` trusts only the built-in keys unless told otherwise
- Card data downloads have size limits and timeouts on every platform, and the app fetches them over HTTPS only (a redirect to plain HTTP is refused); the leader tool's downloads through its proxy are HTTPS only too
- The elevated update helper writes its failure report only beside a download the app made, and only as a new file, so an administrator prompt can't be used to write a file wherever its arguments point or to overwrite one that is there (a link included); it also reads its signature and copies its download only up to the update size limit, whatever the download folder holds
- The release build's GitHub actions are pinned to exact versions

## [2.3.1] — 2026-12-15

### Fixed

- Android: 2.3.0 opened on a blank dark screen every time; if you're on 2.3.0, install this version's APK from the download page over it (your events are kept), since 2.3.0 can't show its own update

## [2.3.0] — 2026-12-14

### Added

- The leader picker keeps its search, colours and set as you left them, and your last 30 events each keep the rounds you left open, also after a restart
- When Android's installer was cancelled, the update banner and Settings › Updates offer **Try again**

### Fixed

- Windows installer: a first install into a folder you chose that already held other files (Downloads, say) deleted them; it now adds only the program, and only an earlier Timtapper install's own files are cleared
- Android: an update's confirmation asked for while you were in another app now opens when you come back to Timtapper, instead of never
- Every reason an update can fail is now in your language; a technical one says the details are in the log instead of showing raw text
- An update failing with administrator rights now says why in the log; one that hangs while checking the new program's version gives up after 30 seconds
- An update cancelled or failed midway leaves no half-copied program beside Timtapper; an all-users install's leftover old program is removed when Timtapper is uninstalled
- When GitHub and GitLab both have the newest version and one is still uploading its files, the update comes from the one that has them all
- A leader portrait that didn't download is fetched again at the next daily check, instead of only after the next new set
- On the web, every open Timtapper tab reloads when a new version takes over, instead of only one (the others lost their files)
- The Windows app reads its pictures and styles from its own program file even after an update has replaced it
- README credits: Material Icons are named with the licence they ship under (CC BY 4.0)

### Changed

- Android: an update from the app is installed the way Android provides for an app updating itself, not opened like a downloaded file, and the app allowed no unencrypted connections (which left 2.3.0 on a blank screen: 2.3.1 again allows them to the phone itself only, where the app draws its screens); this may spare you Play Protect's "Harmful app blocked" warning on later updates
- GitLab's release files are the same ones GitHub's build makes (GitLab no longer builds its own); its free build minutes ran out, which had also kept GitLab Pages on the old site

## [2.2.0] — 2026-12-14

### Fixed

- Android: on a phone whose Android System WebView was never updated (Android 11's own, for one) the app opened blank or without its fonts, icons and pictures, and the leader picker didn't open properly; it now works there too
- Android: the 32-bit APK (armeabi-v7a) is tried on a 32-bit phone and works; an APK no longer carries leftover copies of older builds' files

### Changed

- The Android app targets Android 16 (it was built for Android 14, which Play Protect will warn about on newer phones); it draws edge to edge, clear of the system bars and the keyboard, and the back button keeps working with Android 16's predictive back
- Settings › About shows only the app, its version, the author, Breren, the licence and the links; the fonts, icons, jester, libraries and card-art notices moved to a new **Thanks** section after it

### Added

- A **Simulator** tab: type how many players there are and step a record (4-1, 3-3 …); it shows the top that record finishes in and the ranks it stands for, and every record of as many rounds, best first (tap one to ask about it); the field size and record are remembered

## [2.1.0] — 2026-12-13

### Added

- While you play an event with its number of players set, the event shows which top your Swiss record so far is on track for and the ranks it stands for ("On track for Top 64 · about #20–#94 of 300"), updated with every result

### Fixed

- The Windows app is styled again: 2.0.0 and 2.0.1 shipped the program without its stylesheets, pictures and fonts (dx keeps them in a folder beside the exe, which neither the portable exe nor the installer carried), so it ran unstyled, and 2.0.1 also stayed blank for 2 seconds at start; the release now carries them inside the exe

## [2.0.1] — 2026-12-13

### Fixed

- The app shows its own icon again: 2.0.0 showed Dioxus' logo for the Windows program, window and taskbar and on the Android home screen, and the web page had no icon in the tab
- No flash on start: Android showed a white screen with a generic icon, then a frame of the app's text unstyled, and Windows a white window for half a second; the app now opens in the theme's own background and shows only once it is styled

## [2.0.0] — 2026-12-10

### Changed

- The app is now built in Rust: faster start on every platform; your data carries over. Your events, leaders and backups open as they were, and the app opens in the language, theme and light or dark mode you chose
- Windows: the installer (`timtapper-<version>-windows-x86_64-setup.exe`) upgrades a 1.x install in place and keeps your data; the zip is replaced by a portable app (`timtapper-<version>-windows-x86_64-portable.exe`) that installs nothing. On the first start the data folder moves from `%APPDATA%\Your Company\Timtapper` to `%APPDATA%\Breren\timtapper`
- Android: installs over 1.x as an update and keeps your events and settings. The armeabi-v7a APK, for old 32-bit phones, is built but hasn't been tried on one yet; the universal APK covers them too
- Web: opens in about a second, the first visit included, works offline after it, and loads nothing from other sites (1.x fetched its Python engine and graphics from jsDelivr and Google); visitors of the old site move to the new app on their next visit, events and settings included
- Share cards: a long title or leader name shrinks and wraps instead of ending in "…", and a name that is one long word breaks between letters
- The scrollbar follows the theme on Windows
- The README, the user guide (with troubleshooting) and the development guide are rewritten; `docs/design-decisions.md` says why the app was rewritten and how the switch was rolled out

### Added

- An in-app updater on Windows and Android: once a day it asks GitHub and GitLab for a newer release (Settings › Updates; it can be turned off), and installs one only when its signature and BLAKE3 checksum match the release keys built into the app, then restarts into it
- An About section in Settings: the version and build, who makes it, its licence and every bundled licence, each readable in place, and links to the source, releases, changelog and bug reports
- A daily log file in the data folder (`LOG_LEVEL` sets the detail)
- Every release file now comes with a `.b3` checksum and a `.minisig` signature, and the README says how to check them by hand

### Removed

- The Python app and its formats: the Python wheel, the source archive and the Windows zip are no longer released

## [1.5.0] — 2026-10-19

### Added

- Added a quick start to every visit of the web version after the first: it keeps a ready-started copy of its Python engine and its own files in the browser, and is ready in about a second instead of four
- Added background updates to the web version: a new release downloads while you use the app and takes over on a later visit

### Changed

- Made the web version start Python as the page opens instead of once its graphics engine has loaded: a first visit is ready in about 12 s instead of 16 at 18 Mbit/s
- Made the web version download 2.3 MB less on a first visit: its image library and the leader portraits load only when needed
- Added the release date of EB05 to the bundled leader catalogue

### Fixed

- Fixed the web version showing no text after an update when the browser had stored a font file badly: each release now asks for its own copy of the fonts
- Fixed the web version waiting up to 4 s for Flutter's unused service worker before starting

## [1.4.0] — 2026-10-14

### Added

- Added an instant start to the web version: the page shows your events, each event's rounds and the Stats and Settings tabs the moment it opens, from a copy the app saves after every change, while the app starts behind it; edits wait for the app ("Opening…"), which takes over on the screen you're on, and *New event* opens the new event as soon as it's ready
- Added a GitLab Pages mirror of the web version at ran-n.gitlab.io/timtapper

### Changed

- Made the web version's first start download the app, Python and Flutter side by side instead of one after another: about 8 s instead of 15 on a fast line
- Dropped the Windows launchers from the web version's Python archive, so every visitor downloads 0.3 MB less

### Fixed

- Fixed the web version saving its whole database to the browser's storage after every read, not only after changes

## [1.3.1] — 2026-10-14

### Changed

- Moved the web version to timtapper.breren.com; ran-n.github.io/timtapper now redirects there, and the Codeberg mirror stays at ran-n.codeberg.page/timtapper
- Made the web version start faster: it no longer loads the image library before the first screen, and downloads about 0.5 MB less

## [1.3.0] — 2026-10-13

### Added

- Added a web version that runs in any browser, iPhones included, at ran-n.github.io/timtapper (mirror: ran-n.codeberg.page/timtapper): events are kept in the browser's storage, sharing opens the share sheet or downloads the image, and backups download and import through the browser
- Added a universal Android APK (every chip type in one file) to the release downloads, built with `scripts/build_android.py universal`
- Added an "Open in browser" button to the README
- Added the rendered UI tests on every platform the app ships to: the same flows and snapshot baselines now run on desktop (`-m desktop`), in a browser (`-m web`) and on an Android emulator (`-m android`), against driven builds made with `scripts/build_driven.py`
- Added `scripts/demo_driver.py` (the demo data and driver commands shared by every target), `scripts/driven_main.py` (the entry point of the driven web and Android builds) and `scripts/serve_site.py` (a local stand-in for the static hosts, with the channel the driven builds poll)
- Added platform checks for the desktop and Android builds, matching the web ones: events survive the app being killed, sharing reaches the system's share sheet or save dialog, and a backup restores through the system's own file picker (`scripts/android_phone.py` drives the emulator through adb, booting the generic `generic_phone_api34` AVD when none runs)
- Added a test that the database migrations build exactly the schema the models describe, so a model change without its migration fails before release
- Added a Windows installer (`timtapper-<version>-windows-x64-setup.exe`) next to the portable zip: it installs without an admin prompt, adds a Start-menu entry, an optional desktop shortcut and an uninstaller, and upgrades in place. `scripts/build_windows.py` builds both and leaves out the ~9 MB of debug Python modules flet bundles

### Changed

- Moved the win rate on the event share card up onto the leader code's line, so it no longer sits against the bottom of its box
- Moved the desktop snapshot baselines to `tests/rendered/baselines/desktop/`; web and Android have their own folders beside it
- Raised the test coverage gate to 100% branch coverage

### Fixed

- Fixed the leader picker's search hint being cut off on narrow screens (in English on 360 dp phones, in Spanish on any 360 dp screen): it now reads "Name, code or color", beside the search icon
- Fixed the app failing to start when `LOG_LEVEL` names no log level (e.g. `verbose`): it now warns and logs at INFO
- Fixed the web version losing changes without a word when the browser refuses to save them: it now says so and suggests exporting a backup
- Fixed an edit on the event screen that the database fails to write going unreported: it now says the change could not be saved
- Fixed a portrait download that fails mid-write (a full disk) leaving its half-written file in the app's storage
- Fixed restoring a backup looking each leader and set up again for every round and event: a large backup now restores in far fewer queries
- Fixed every start reading the bundled leader list twice
- Fixed Settings showing no brightness mode picked when the saved one isn't System, Light or Dark: it now falls back to System
- Fixed the browser tests (`-m web`) erroring when the rendered web tests ran before them: the whole run now shares one Playwright
- Fixed Android snapshot tests (`-m android`) failing by a few pixels after a display resize or a cold boot: every capture now re-reads the status and navigation bars it is cropped by
- Fixed two leader-update tests failing in `-m live` after the rendered web target: tests that use Playwright now run last, after every asyncio test

## [1.2.1] — 2026-10-13

### Changed

- Shortened the README to a first read with a download button for the latest release; every feature in detail now lives in `docs/FEATURES.md`, and building, testing and the leader catalogue in `docs/DEVELOPMENT.md`
- Retook the README screenshots

### Removed

- Removed every portrait taken from another site: all 138 bundled portraits are now cropped from the card art by `scripts/build_leaders.py`

### Fixed

- Fixed the leader portraits that cut off, or missed, the leader's face: all 138 were checked by hand against the full card, each now frames the whole head, and the two-character cards ST12-001 and ST30-001 show both faces
- Fixed the "SAMPLE" watermark showing across the face in 32 portraits: it's now removed before cropping, recovered exactly where it's see-through and painted over from the surrounding art on the 4 cards where it's solid
- Fixed Settings showing 1.2.0 as the app version
- Fixed `scripts/build_android.py apk` rejecting every release APK as unsigned: APKs carry only v2/v3 signatures, which keytool can't read, so they're now checked with the Android SDK's apksigner
- Fixed the leader picker keeping its old order after a round's opponent was changed (or the round made a bye or played again): it lists your most-played opponents first, and now counts the change straight away
- Fixed a leader update stopping halfway when a card image was too large to open safely: that leader's portrait is now skipped and the rest still download

## [1.2.0] — 2026-10-13

### Added

- Added the Dracula (with its Alucard light palette) and Rosé Pine (Main and Dawn) themes
- Added `scripts/build_android.py`: a Google Play bundle or per-ABI APKs signed with the upload key (never the debug key), checked for its certificate and copied into `dist/` with the version in the name
- Added a privacy policy (PRIVACY.md) for the Google Play listing: nothing collected, public card data downloaded only

### Fixed

- Fixed the portraits of OP03-022, OP10-099 and ST13-001 to frame their faces
- Fixed a portrait download cut off mid-write counting as downloaded and never being fetched again
- Fixed a damaged downloaded portrait stopping every share card showing that leader from rendering
- Fixed saving a round's kind unchanged switching a best of 3 to that stage's usual best-of
- Fixed an unexpected error in the daily background set check escaping instead of being logged
- Fixed card codes with a trailing newline passing as card codes

### Security

- Fixed backup restore accepting any text as a leader or set code: a crafted file could point portrait lookups outside the portrait folders

## [1.1.0] — 2026-10-13

### Added

- Added each set's English release date, bundled and synced from Limitless TCG; a main set still missing one is asked for again at the daily check

### Changed

- Changed a new event's set from the newest set to the main set out on its date; changing the date moves the set with it unless it was picked by hand

## [1.0.0] — 2026-10-13

### Added

- Added Swiss, top cut and bye rounds: a bye has no opponent, counts as a win in the event standing and shows a jester where a leader would be
- Added best of 3 rounds holding each game's turn order, result and who chose the turn order (higher seed in game 1, then the previous game's loser, overridable); top cut defaults to best of 3 and any round switches between Bo1 and Bo3
- Added a confirmation before a Bo3→Bo1 or played→bye switch drops games holding a result or turn order
- Added the set an event was played in (newest by default) and a dropped flag; placement shows as a bracket ("Top 4 · #3 of 32", "1st place", "Dropped")
- Added a set filter to the events list and stats screen, and leader portraits in the stats leader filter
- Added a game record, per-game turn and die splits and a who-chose-the-turn split to stats; a best of 3 counts once in the match record and byes stay out of win rates and matchups
- Added the leader's portrait to the header of share cards for stats narrowed to one leader
- Added default event names from the type and count ("Local #4"), following a type change until renamed; a new event left unchanged is discarded
- Added a "60 of N leaders — search to find the rest" line when the leader picker's list is cut
- Added backup format version 3 (round kinds, best-of games, set, dropped); version 1 and 2 files still restore
- Added translated backup errors that name the event, round and game at fault
- Added CI on GitHub, GitLab and Codeberg running `scripts/ci.sh` (locked sync, format check, lint, tests with the coverage gate)
- Added golden-image tests for the share cards and rendered baselines for Spanish, Galician, empty, bye and Bo3 screens

### Changed

- Changed event types to Bandai's official tiers: Pirates Party, locals, release event, sealed, Heroines Battle, team battle, Store Championship, Treasure Cup, Flagship Battle, Extra Grand Battle, regional, national and World Championship, plus testing and other
- Changed rounds to stay collapsed unless opened, and an opened round to stay open until closed
- Changed the share card's event name to shrink and wrap onto a second line instead of being cut
- Changed the launcher icon to the bare mark centred in Android's adaptive-icon safe circle, without the name

### Removed

- Removed the "online" event type: stored online events and those in old backups become "other"

### Fixed

- Fixed rendered share cards and exported backups piling up in the temp folder: ones older than a day are deleted
- Fixed saving a share card or backup over an existing file on desktop keeping the old file's contents
- Fixed the database error screen showing in English whatever the chosen language
- Fixed a failed background leader update or backup restore going unreported; both now log and show the error
- Fixed the startup leader check crashing on a last-check time stored without a time zone
- Fixed a leader catalogue entry with a non-text name, colour or set breaking the whole sync
- Fixed a full or read-only portrait cache aborting the portrait download instead of skipping that portrait

## [0.5.2] — 2026-10-12

### Added

- Added a startup report under the "could not open its database" error: app, Python, SQLite, SQLAlchemy and Alembic versions, the database file with its tables and migration stamp, the bundled migration files and the log of the attempt, selectable so it can be copied off a phone

## [0.5.1] — 2026-10-12

### Fixed

- Fixed the Android app failing on first start with "no such table: color": the migrations ship compiled, and Alembic skipped them, so no tables were created

## [0.5.0] — 2026-10-12

### Added

- Added rendered UI tests (`uv run pytest -m desktop`, Windows) that drive the real app with real mouse clicks and check the captured pixels: split record badges, type pills, portrait frame bands, die pips, picker dots at 360 dp, tap-to-cycle and colour filtering
- Added whole-screen snapshot tests against approved baselines in `tests/rendered/baselines/`, refreshed with `TIMTAPPER_UPDATE_BASELINES=1`
- Added `scripts/app_driver.py` and `scripts/app_window.py`, which run, capture and click the real app on demo data; `make_screenshots.py` now uses them
- Added widget, portrait-crop and watermark-lift tests, including property-based ones, for the 0.4.0 changes
- Added where you finished and how many played to every ranked event, typed in place on the event screen and shown as "#3 of 32" on its tile; testing sessions have no standings
- Added a search field and a Filters panel (your leader, event type) to the events list, kept while you open an event and come back
- Added the app's logo, framed leader portraits, a placement band and each round's turn order, die roll and result to the share cards
- Added backup format version 2, which carries placement and players; version 1 files still restore
- Added a 99% branch-coverage gate (`uv run pytest --cov`), a `regression` test marker, a golden backup file and rendered baselines for 125% display scaling and Spanish settings at 360 dp

### Changed

- Changed round rows to fit on one line at 360 dp, with a smaller opponent portrait and short names for Donquixote Doflamingo and Eustass "Captain" Kid
- Changed leader names to wrap between words instead of being cut with an ellipsis
- Changed the stats screen's best and worst matchups to a row each, with the record beside the name

### Removed

- Removed draws: the OPTCG has none, so rounds are Win or Loss only; stored draws and draws in old backups become losses

### Fixed

- Fixed the event type dropdown clipping "Regional" to "Regiona" at 360 dp
- Fixed "Sistema" wrapping mid-word in the Spanish brightness selector at 360 dp
- Fixed leader names from optcgapi.com keeping a card-code suffix with no set number (e.g. "- P-001") or leading spaces

## [0.4.0] — 2026-10-12

### Added

- Added two-face portraits for cards with two characters: a list of boxes in `scripts/portrait_crops.json` gives each face its own vertical strip, used for ST22-001 Ace & Newgate
- Added `scripts/portrait_overlays.json`, which lists where the card image's "SAMPLE" watermark crosses a face so `build_leaders.py` lifts it off before cropping

### Changed

- Changed the die-roll badge on round rows to a green six-pip die when won and a red one-pip die when lost
- Changed records to show the win-loss record and the win rate as two separate badges on the events list and the stats screen
- Changed event tiles on the Events tab to show the event type as a badge with an icon at the top
- Changed the leader picker's colour filter to a single row of colour dots
- Changed leader portraits to have a border in the leader's colours

### Fixed

- Fixed the red Shanks (OP09-001) leader portrait showing only his hair
- Fixed the Belo Betty (OP05-002) leader portrait showing only one eye and her forehead
- Fixed the Ace & Newgate (ST22-001) leader portrait cutting off half of Ace's face and leaving out Newgate

## [0.3.1] — 2026-10-12

### Changed

- Changed the logo from a red card with a gold arc (Spain's flag colors) to a blue card with an orange arc, in the launcher icon, window icon, in-app mark and README wordmark

### Fixed

- Fixed the version shown in *Settings → About*, which still read 0.2.0 after the 0.3.0 release

## [0.3.0] — 2026-10-12

### Added

- Added color chips and a set dropdown to the leader picker: a leader must have every selected color, sets run newest first (OP, EB, ST, PRB), and filters reset each time the picker opens
- Added turn order and die roll to every round row next to the result; tapping any of the three cycles its value and saves it without expanding the row
- Added `scripts/make_screenshots.py`, which takes the README screenshots from the real app on a throwaway demo database (Windows only)
- Added screenshots of the events list, an event, the leader picker, stats, settings, the light theme and a share card to the README

### Changed

- Changed the event screen's delete button into a ⋮ menu holding "Delete event", so a destructive action is no longer one tap away
- Changed event tiles to give the event name its own line, with the record pill beside the leader name, so names are no longer cut short
- Changed the README into a fuller overview: grouped features, screenshots and a section on regenerating them

### Fixed

- Fixed the desktop window ignoring its phone shape and opening at 1280 × 720: the size is now applied before the saved preferences are read

## [0.2.0] — 2026-10-11

### Added

- Added automatic leader updates: once a day at startup the app checks optcgapi.com's set list in the background and downloads leaders and portraits only when a new set is listed, with a short notice when new leaders arrive; failures are logged and retried on the next start
- Added the set ids the bundled list was built from to `leaders.json` (`"sources"`), written by `scripts/build_leaders.py`
- Added a small portrait next to every leader (events list, picker, event, rounds, stats), a 160 px face crop from the card art (sharp at 56 dp on 3× screens); the 138 bundled leaders ship theirs, and *Update leaders* downloads portraits for new ones
- Added `--force` to `scripts/build_leaders.py`, which now also writes the bundled portraits, each cropped around the face set for that card in `scripts/portrait_crops.json` so every portrait shows the leader's face
- Added the app logo: a red card mid-tap with a rising bar chart over the name "timtapper", its "app" highlighted in gold, as the launcher icon; the bare mark shows in the events app bar, on the empty events screen, in *Settings → About* and as the Windows window icon, and the README carries it as a wordmark (`docs/logo.png`); `scripts/make_icon.py` draws them all

### Changed

- Changed the desktop window to open phone-shaped (412 × 892, centred, no smaller than 360 × 640), so the mobile layout looks the same as on a phone
- Changed *Update leaders* and the background check to share one update path, so they can never run at the same time

## [0.1.0] — 2026-10-11

### Added

- Added events (testing, locals, regional, national, online, other) with name, date, own leader and notes, all edited in place
- Added round logging per event: opponent leader, W/L/D result, turn order, die roll, top cut and notes; rounds without a result stay open and don't count in stats
- Added stats screen with overall record, win rate, 1st/2nd and die-roll splits, best/worst matchup (3+ games), recent form and a per-leader matchup table, filterable by own leader and event type
- Added shareable 1080×1350 PNG cards (event result, matchups, overall summary) rendered on-device with Pillow and handed to the share sheet, with a save-dialog fallback on desktop
- Added a bundled catalogue of 138 leaders (up to OP17) and an in-app "Update leaders" action backed by optcgapi.com
- Added JSON backup export and validated, all-or-nothing import
- Added English, Spanish and Galician translations, and system/light/dark themes
- Added a local SQLite database with Alembic migrations applied on every start
- Added `scripts/build_leaders.py` to refresh the bundled leader list and `scripts/make_icon.py` to draw the app icon
