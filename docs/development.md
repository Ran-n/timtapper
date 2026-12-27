<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/13 16:19:34.144622
+ Revised: 	2026/12/27 14:04:08.500211
-->

# Development guide

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Contributing](../CONTRIBUTING.md) · [Changelog](../CHANGELOG.md)

Building, testing and releasing Timtapper on every platform. New here? Get the code, then read
[The app](#the-app) and [Tests](#tests); [CONTRIBUTING.md](../CONTRIBUTING.md) says how to send a change.

[Get the code](#get-the-code) · [The app](#the-app) · [Releases](#releases) · [Rendered tests](#rendered-tests) ·
[Tests](#tests) · [Backlog](#backlog) · [Project layout](#project-layout)

## Get the code

| Forge  | HTTPS                                    | SSH                                  |
|--------|------------------------------------------|--------------------------------------|
| GitHub | `https://github.com/Ran-n/timtapper.git` | `git@github.com:Ran-n/timtapper.git` |
| GitLab | `https://gitlab.com/Ran-n/timtapper.git` | `git@gitlab.com:Ran-n/timtapper.git` |

Up to 1.5.0 the app was written in Python with Flet; that tree is in the history (tag `v1.5.0`), and
[design-decisions.md](design-decisions.md) says why it was rewritten.

## Backlog

Planned work lives in [TODO.md](../TODO.md), one self-contained item each, in priority order (first = next);
ideas not planned yet are parked in [BACKLOG.md](../BACKLOG.md).

## Stack

| Layer   | Technology                                                                          |
|---------|-------------------------------------------------------------------------------------|
| UI      | Dioxus 0.7.10 (WebView2 on Windows, the system WebView on Android, wasm on the web) |
| Storage | SQLite via rusqlite (bundled); on the web SQLite in wasm, file bytes in IndexedDB   |
| Images  | tiny-skia; text read with skrifa and drawn with ab_glyph's rasterizer; Poppins (OFL) |
| Tooling | cargo, clippy, rustfmt, dx (dioxus-cli); Python 3.14 with uv for the build, release and test scripts |

## Requirements

- The Rust toolchain `rust-toolchain.toml` pins (with the wasm and Android targets); rustup installs it.
- `dx` at the same version as the `dioxus` crate: `cargo install dioxus-cli --version 0.7.10 --locked`.
- Python 3.14 and [uv](https://docs.astral.sh/uv/) for `packaging/` and the rendered tests (`uv sync` installs what
  `pyproject.toml` lists: pytest, Playwright, blake3, websockets, Pillow, ruff).
- Web builds compile SQLite's C code for wasm: point `CC_wasm32_unknown_unknown` and `AR_wasm32_unknown_unknown`
  at a clang that has the WebAssembly target, e.g. the NDK's `toolchains/llvm/prebuilt/windows-x86_64/bin/clang.exe`
  and `llvm-ar.exe`; Node for the web build's brotli copies.
  The web's compile check, with the feature set the web build uses (`packaging/web/build.py`): with the NDK's clang in
  `CC_wasm32_unknown_unknown` and its `llvm-ar` in `AR_wasm32_unknown_unknown`, run
  `cargo check -p timtapper --target wasm32-unknown-unknown --features timtapper/web` (the whole app, not one crate).
- Android builds: `ANDROID_HOME` (the SDK), `NDK_HOME` (an NDK, 28.2 tested) and `JAVA_HOME` (JDK 21).
  dx 0.7.10 on Windows hands the NDK clang its argument file with backslashes that clang drops, so
  `.cargo/config.toml` routes Android links through `packaging/android/ndk_link.py`; on another host set
  `CARGO_TARGET_<TRIPLE>_LINKER` to the NDK clang instead.
- Windows installer: [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`).

## The app

Each crate, and the part of the Python app (tag `v1.5.0`) it was ported from, with that part's tests:

| Crate                     | Ported from                                                                 |
|---------------------------|-----------------------------------------------------------------------------|
| `crates/model/events`     | `events/domain.py`, `events/naming.py`, the rules of `events/repository.py` |
| `crates/model/stats`      | `stats/compute.py` (leaders keyed by card code, not database id)            |
| `crates/model/catalog`    | `core/card_colors.py`; the rules of `catalog/repository.py` and `catalog/sync.py`; parsing of `catalog/optcgapi.py` and `catalog/limitless.py`; cropping of `catalog/portraits.py` |
| `crates/platform/catalog_fetch` | the downloads of `catalog/*.py`, `ui/leader_updates.py`'s daily check, the downloaded-portrait folder |
| `crates/platform/prefs`   | Flet's `SharedPreferences` (a JSON file; local storage on the web)          |
| `crates/tools/leaders`    | `scripts/build_leaders.py` (and its placements, now in `data/`), fetching only through a `socks5h://` proxy |
| `crates/model/backup`     | `backup/json_backup.py` (export byte for byte as Python's)                  |
| `crates/model/i18n`       | `i18n/__init__.py` and `i18n/translations.py` (Spanish and Galician tables) |
| `crates/model/share`      | the event, matchups and summary cards of `share/render.py`                  |
| `crates/platform/storage` | `events/repository.py`, `catalog/repository.py`'s tables, restoring backups, the web's IndexedDB copy; `SharedStore`, the one database every screen shares |
| `crates/platform/tcg_plus` | a Bandai TCG+ client (events and their details, rounds, standings, results, deck leader, profile, token refresh, paced calls; and the entry and withdrawal writes, sent once) ([Bandai TCG+](#bandai-tcg)) |
| `crates/model/tcg_import` | the mapping of TCG+ answers into an event, its rounds and standings (pure: plain input types, no client); series title to event type; games from the counts |
| `crates/platform/tcg_importer` | the import over the client (and the entry and withdrawal writes, each sent once): the player's list, one import or refresh (standings saved per round), the resumable "import all" queue, the sign-in renewal |
| `crates/platform/notify`  | system notifications for live TCG+ notices: a Windows toast (WinRT; the Start-menu shortcut `Timtapper.lnk` that carries the app id, `shortcut.rs`: the installer's, or one a portable build writes on its first toast; the test writes and removes `Timtapper test.lnk`), an Android notification through `packaging/android/LiveNotifier.kt`, none on the web (`Unsupported`); the access decision is pure (`policy.rs`) |
| `crates/platform/clock`   | the clock: now (backup stamps, the leader check) and today's local date, the browser's on the web |
| `crates/ui/shared`        | `ui/theme.py`, `ui/widgets.py`, the app's own `Dropdown` (`dropdown.rs`: every dropdown list, no native `select` anywhere in `crates/ui`, a test greps for it), the notifier and confirm dialog, the logo's cheer (`widgets/brand.rs`, drawn from `assets/champion.svg`) and the full-screen logo (`showcase.rs`); `Services`, what the app wires and screens use; the translated sentence of every store error |
| `crates/ui/workspace`     | `ui/app.py`: the routes, the top and navigation bars, the theme on the page |
| `crates/ui/settings`      | `ui/settings_view.py` (language, theme and mode, leader update, backup) |
| `crates/ui/events`        | `ui/events_view.py`, `ui/filters.py` (the Events tab: search, filters, new event) |
| `crates/ui/stats`         | `ui/stats_view.py` (the Stats tab and its two share cards) |
| `crates/ui/simulator`     | the Simulator tab (new in the Rust app): where each record finishes in a field of a given size, and the tops one so far can reach |
| `crates/ui/event`         | `ui/event_view.py` (the event screen, edited in place); the leader picker (`ui/leader_picker.py`) is in `crates/ui/shared` |

Build (from `crates/app/timtapper`):

```sh
dx build --release --platform desktop                                     # target/dx/timtapper/release/windows/app
dx build --release --platform web                                         # target/dx/timtapper/release/web/public
dx build --release --platform android --target x86_64-linux-android       # an emulator; aarch64-linux-android for phones
```

dx 0.7.10 builds one Android ABI at a time, writes `versionCode = 1` and signs nothing, so Android would refuse
its APK as an update of the Python app. The Android release is one command from the repository root instead:

```sh
python packaging/android/build.py [<version>]  # default: the workspace version
```

It writes `dist/timtapper-<version>-<abi>.apk` for arm64-v8a, armeabi-v7a and x86_64,
`dist/timtapper-<version>-universal.apk` (all three) and `dist/timtapper-<version>.aab`, each with a `.b3`
checksum (`b3sum --check` reads it). Each gets the Python build's version code
(`(major*10000 + minor*100 + patch)*10000`, plus 1000/2000/4000 for armeabi-v7a/arm64-v8a/x86_64, 5000 for the
universal APK so it installs over any of them, nothing for the AAB) and is signed with the upload key (`../secrets/timtapper-upload.jks`, alias `upload`;
`TIMTAPPER_KEYSTORE`, `TIMTAPPER_KEY_ALIAS` and `TIMTAPPER_KEY_PASSWORD` override): APKs with apksigner, the AAB
with jarsigner. The version must be above the one installed (Android refuses a lower version code as an update).

The armeabi-v7a APK was tried on 2026-12-14 on an Android 11 emulator image that runs 32-bit ARM code
(`system-images;android-30;google_apis;x86_64`, whose ABI list has armeabi-v7a; the shared API 34 phone translates
only arm64): `adb install --abi armeabi-v7a` gives `primaryCpuAbi=armeabi-v7a`, and the release starts, opens an event,
picks a leader and shares. Try a release APK on an emulator only offline (`adb shell cmd connectivity airplane-mode
enable` before starting it): unlike the driven build, a release runs its daily leader check at once, and the emulator
reaches optcgapi.com and Limitless TCG from this machine's address. It builds only through a patched copy of Dioxus's `manganis` (`vendor/manganis`, wired by
`[patch.crates-io]` in `Cargo.toml`): 0.7.10 refuses every 32-bit Android target in a callback nothing here uses.
`vendor/manganis/PATCHED.md` says what changed and what to do on a Dioxus upgrade; `vendor/` stays out of the workspace,
so its code is built as published and not linted.

Old Android WebViews (before Chrome 84, e.g. Android 11's stock WebView 83 on a phone that never updated it) need two
things the app does itself (found 2026-12-13 on an Android 11 emulator):

- Dioxus's interpreter uses `FinalizationRegistry` and its eval channel `WeakRef`; without them it runs no edits and
  the window stays blank. The start page (`INDEX` in `launch.rs`) defines stand-ins first when they're missing.
- Dioxus answers every asset extension it doesn't know (fonts, PNG, WebP) as `text/html`, and on a WebView without
  document-start scripts wry parses each `text/html` answer as a page to add Dioxus's start script (a release has one:
  `with_disable_context_menu(true)`), which mangles the file: no fonts, icons or pictures. `phone_assets.rs` serves
  the APK's `/assets/…` itself with the types in `asset_types.rs`; a test fails if any shipped non-page asset would be
  `text/html`. The driven build has no start script, so the rendered tests can't catch this: check a release APK.
- Stylesheets keep to what Chrome 83 knows: a rule it doesn't know is dropped (`inset: 0` left the scrim, and every
  sheet in it, unsized). dx minifies CSS with lightningcss for the targets in the root `.browserslistrc` (found from
  dx's working folder upwards; without it, `defaults`, which folds four edges back into `inset`), so that file adds
  Chrome 83. `packaging/android/webview_floor.py` stops an Android build whose APK or bundle has a stylesheet with a
  feature 83 lacks (`accent-color`, `inset`, `dvh`/`svh`/`lvh`, `aspect-ratio`, `:has`, `:is`, `:where`, `color-mix`, `@container`),
  and a test in `asset_types` checks the sources for the same list. Flex `gap` (Chrome 84) isn't used: flex children
  are spaced with margins (only grids use `gap`), which `ui/shared`'s `styles.rs` tests check. The focus ring is a
  plain `:focus` rule, with `:focus:not(:focus-visible) { outline: 0 }` in a rule of its own, so Chrome 83 drops only
  that rule and keeps the ring. The build also empties the Gradle project's `assets` first: dx adds each build's hashed files
  beside the last's, so old stylesheets and fonts shipped too.

The rendered suite can't run there: Playwright needs `Element.checkVisibility` (Chrome 105). `android_phone.py` reads
both Android 11's and 14's `dumpsys window` bar names.

On the way it puts the app's own Android parts into dx's Gradle project (`packaging/android/activity.py`): the
activity (`MainActivity.kt`: the back button, and sharing) and the `FileProvider` shares go through. A shared card is
written to the app's cache folder (`shared/`, only the latest kept) and handed over as a `content://` URI, so it
never lands in the gallery, and a failed write leaves nothing behind.

**No build-machine path in a release.** A Rust binary keeps the source path of every panic location, which names
the user who built it. `packaging/release_env.py` gives release builds `RUSTFLAGS` with `--remap-path-prefix` for
the home folder, `RUSTUP_HOME`, `CARGO_HOME` and the workspace (to `/home`, `/rustup`, `/cargo`, `/timtapper`).
Dioxus's `asset!` also keeps each asset's absolute source path in the binary, which no remap reaches: dx reads it to
bundle the file (canonicalized, so a `subst` drive or a junction doesn't hide it). A bundled app finds its assets by
their bundled path and never reads it again, so the build scripts then overwrite the workspace's path in the built
binary with `////…/timtapper` of the same length (`release_env.scrub`), which keeps the binary's layout; it does
the same to the home folder's path, which C dependencies (aws-lc, under the cargo registry) keep in their assertion
messages as `__FILE__`, in UTF-8 and, built by MSVC, in UTF-16. Then
`release_env`'s `scan` looks through an artifact (zips, APKs and AABs nested to any depth, UTF-8 and UTF-16 text) for the home
folder or the user name; the build refuses to sign an artifact it finds them in. Check any file by hand with
`python packaging/release_env.py scan <file or folder>`.

The upgrade from the Python app is tested on the emulator (`packaging/tests/test_android_upgrade.py`, marker
`rust_android`): the Python 1.5.0 APK makes an event, the Rust APK installs over it, the event is listed and Share
opens Android's share sheet.

Data compatibility, kept by design and covered by `crates/platform/storage/tests/python_database.rs`:

- The database is the Python app's file at Alembic revision 0006. Opened in place it is upgraded to 0007 (see Schema
  below); the Python app can't open a 0007 file afterwards, and an older Rust build reads it as newer data.
- The data folder is `%APPDATA%\Breren\timtapper\data` on Windows. The Python app (Flet's runner left Flutter's
  template company name) and the first Rust builds kept it in `%APPDATA%\Your Company\Timtapper\data`; the first
  start after the upgrade moves it, before anything opens it (`timtapper_paths::prepare`, `migrate.rs`): a rename, else
  every file copied and checked by size and BLAKE3, then the old folder and its empty parents deleted. A failed move
  leaves the old folder whole and nothing new behind; that run uses the old folder, logs the error and shows it as a
  notice, and the next start tries again. When both folders exist the new one is used and a warning names the old.
  WebView2 keeps its own folder (a browser cache) in `%LOCALAPPDATA%\Breren\timtapper` (Dioxus's default,
  `%LOCALAPPDATA%\timtapper\EBWebView`, is deleted), unless `WEBVIEW2_USER_DATA_FOLDER` names one. The move is tested
  in the real app by `packaging/tests/test_data_folder_move.py` (marker `rust_windows`). On Android the folder is the
  app's files folder + `data`, the IDBFS record
  `/home/pyodide/.timtapper/timtapper.db` in IndexedDB on the web. `TIMTAPPER_DATA_DIR` overrides it.
- Settings: the Python app kept the language, theme and mode through Flutter's `shared_preferences` (legacy API) as
  `flutter.timtapper.lang`, `flutter.timtapper.palette` and `flutter.timtapper.theme` (the mode): on Windows in
  `%APPDATA%\Your Company\Timtapper\shared_preferences.json` (the data folder's move leaves it there), on Android in
  `shared_prefs/FlutterSharedPreferences.xml` beside the files folder, on the web in local storage, each value
  JSON-encoded. The first start of the Rust app reads them and saves each value it knows under its own key
  (`timtapper_prefs::legacy`, called from `settings.rs`); an unknown value is logged and skipped, a missing or unreadable
  store is logged at info. It then sets `python_settings_checked` to `1`, so later starts never look again. A value
  that couldn't be saved sets the marker to `pending`, and a run that also can't write the marker leaves none: either
  way the next start looks again and saves what is still missing, the marker alone deciding (a value already saved or
  chosen since is never overwritten); a store that couldn't be read leaves the marker as it was, and the next start
  reads the store again. The formats are recorded in `legacy.rs` and in `crates/platform/prefs/tests/fixtures/`
  (the Windows one copied from a real Python install; the Android and web ones from the plugin's source,
  `LegacySharedPreferencesPlugin.kt` and `shared_preferences_web.dart`). The Windows carry-over is tested in the real
  app by `packaging/tests/test_settings_carry_over.py` (marker `rust_windows`).
- Settings file, several copies: `timtapper_prefs::Prefs::set` reads `settings.json` again before every write, so the
  installed and the portable copy each change only the key they set (`two_copies_keep_each_others_settings`). The
  memory then holds exactly what was written, and changes only once the write succeeded. A file that is gone is
  written from memory; a file that is broken is moved aside to `settings.unreadable.json` (a stamped name when that is
  taken) before the write; a file that can't be read (locked, no permission) fails the save and is left alone. At
  start (`settings.rs`, `open_at`) a broken file is moved aside and the defaults apply, while a file that can't be
  read is tried three times, 100 ms apart, then the defaults apply without touching it, and the carry-over waits for
  the next start. Either case is the start's notice, which names the kept file. Known limit: two copies writing at the
  very same instant can still lose one of the two values, since the read and the write are not one locked step.
- Leaders: the bundled `assets/data/leaders.json` is installed when it is newer than the one last installed (its
  `generated` moment, UTC as `YYYY-MM-DDTHH:MM:SSZ`, kept as `bundled_leaders` in the settings; a day alone, `YYYY-MM-DD`,
  is what older builds wrote and still compares correctly, and a list built again on the same day is newer) or the
  database has no leaders, so an online correction survives later starts (new leaders arrive with an app update);
  once a day, after the events load, a background check asks optcgapi.com for the set ids and updates the catalogue
  when one is new (`crates/app/timtapper/src/catalog.rs`). Its state is `leaders_checked` and `leader_sources` in
  `settings.json` in the data folder (local storage on the web); the Python app's values in Flet's preferences aren't
  carried over, so the first Rust start checks once. The state is remembered only after the catalogue was kept, so a
  refused save is checked again at the next start. A build that finds no `bundled_leaders` stamp (the first start after
  an upgrade from 2.3.1 or 1.5.0) installs the bundled list once; 2.3.1 had installed it at every start, so an online
  list fetched before that start was overwritten by it. Every install of the bundled list also marks the daily check due
  (its time is set to 0) and sets `leaders_resync`: the next check then syncs every leader, whatever sets are new (the
  check's `resync` flag, cleared once a sync has run with every portrait, or after 7 daily retries (`PORTRAIT_RETRIES`)
  that still left portraits out; a check that fails, or a sync that left a portrait out, keeps it for the next check,
  up to those retries), so the online names the install overwrote come back. Settings' "Update
  leaders" follows the same rule (`CheckState::synced`).
  The install's steps (`crates/app/timtapper/src/catalog/install.rs`) are in this order: the resync flag and the check's
  time are written first; if that write is refused while the catalogue has leaders, nothing is installed this start (the
  settled rule: storage that can't remember would undo the online names at every start), and the start tells the person
  with the setting sentence ("Could not save this setting — it applies until the app restarts", as the start's problem
  notice, `Opening.problem`); then the list is installed and
  kept; the stamp is written last, after a keep that succeeded. A kill between two steps leaves at most one extra install
  at the next start, with the resync still pending. A failed install or keep with leaders in the catalogue doesn't stop
  the start: the app opens on what it has, the person is told the change isn't kept, and the failure is logged once. A
  keep refused because another tab saved first (stale) and a database that can't be read still stop the start, as does a
  failed install into an empty catalogue. The table in `catalog/install_tests.rs` cuts and refuses every step and checks
  the next start. Downloaded portraits go to `<data folder>/leaders/<code>.webp` (as the Python app kept them; lossless
  WebP), on the web to local storage.
- Backups: every format the Python app wrote (versions 1 to 3) restores, and an export is byte for byte what the
  Python app writes (`crates/platform/storage/tests/writes/export.rs` against a Python-made export). The app adds
  rounds up to `ROUNDS_MAX` (64), but an older database may hold more, so a backup reader accepts up to
  `BACKUP_ROUNDS_MAX` (1000) rounds per event: a bound on a hostile file, not the app's rule, and a file over it is
  refused (`crates/model/backup/tests/formats.rs`).
- The schema is 0007 (see Schema below); a later change comes as a migration of its own. An event type added since
  (`store_treasure_cup`, 2.4.0) is a row, not a schema change: `event_type_id` adds it the first time an event uses it.
  An older version opens the file as before until an event has that type; then it can't read the events and says so.
- Languages: `crates/model/i18n` keeps the Python app's scheme: every text is keyed by its English wording, and
  `src/locales/es.rs` and `gl.rs` hold the Spanish and Galician texts sorted by key (generated once from
  `translations.py`, edited by hand since). The app speaks the language saved in Settings (`lang` in the settings
  file), else the system's (the browser's on the web), else English. To add a text, write it where it is shown as
  `tr("English wording")` (or `ctx.t` / `ctx.tf` in a card, with `{name}` placeholders), and add it to `es.rs` and
  `gl.rs` in the same change, in key order; `cargo test -p timtapper-i18n` fails on a text the code looks up that a
  table lacks, on tables that differ in keys or order, and on a translation whose placeholders differ. A text that
  reaches `tr` through a variable (a label in a list, a theme's name) is written as `to_translate("English
  wording")` where it is defined, so the check reads it too; a lookup whose argument isn't a literal fails the test
  unless its name is listed, with the reason it is still checked, in `crates/model/i18n/tests/i18n/scan.rs`
  (`BY_NAME`: pass-throughs, `to_translate` values, the event types and colours the test adds, the backup errors
  their own test walks).
- Share cards: `crates/model/share` draws the three cards of `share/render.py` with the same layout, fonts and
  colours, and leaves out its last-resort "…": text shrinks, then wraps, and pushes the layout down. At the smallest
  row height a round's pill shrinks with its row and a bye shows "Bye" alone, so nothing sticks out of its panel. The
  app looks each leader's face up as the Python app did: a downloaded portrait first, else the bundled one
  (`dioxus::asset_resolver::read_asset_bytes`, which reads the bundle on every target); a leader without one is an
  empty framed tile. `crates/model/share/tests/cards/` pins each card against its own reviewed image in its `tests/golden/`, pixel for pixel
  (`compare.rs`: a 1-pixel layout slip is a failure), and against the Python goldens copied into
  `tests/fixtures/python/` at layout level (downscaled tenfold, under 3% of pixels off by more than 40), since two
  rasterisers never agree pixel for pixel. The text is read with skrifa and drawn with ab_glyph's rasterizer and
  arithmetic (`src/face.rs`), which replaced ab_glyph's unmaintained font parser without moving a pixel but two.
  After an intended change, run
  `TIMTAPPER_UPDATE_BASELINES=1 cargo test -p timtapper-share --test cards`, look at every rewritten image, and keep
  it. The drawing crates are optimised even in debug builds (`[profile.dev.package.*]` in `Cargo.toml`), so the
  tests take seconds.
- Web: the database lives in memory; after every write `Services::write` (or `Services::changed`) calls
  `SharedStore::keep`, which saves the bytes to IndexedDB, and shows the person an error when that fails (the change
  is then only in memory). Saves run one at a time (`crates/platform/storage/src/keep.rs`): a call made during a save is
  kept by one follow-up save of the bytes as they are then, so a save never names a revision another save of the page
  is replacing (two quick writes in one tab both land; `two_quick_saves_in_one_tab_both_land`). Only the tab holding the Web Locks lock `timtapper-database` opens the database (`browser::claim_writer`);
  another tab shows "Timtapper is open in another tab. Close it, then reload this one." and opens nothing. A tab waits
  two seconds for the lock before it says so, since a page just reloaded can ask before its old self has let go; when a
  new release reloads every open tab at once, the one that had the lock asks first (`was_writer`). The save names
  the revision it loaded at (`revision` on the IndexedDB record, absent = 0) and is refused when another tab has saved
  since, so two tabs never overwrite each other. Without Web Locks the revision check alone guards the saves. A save
  runs to its end even when the call that made it stops waiting (a screen that closed, a cancelled resource): it is
  `detached` in `shared.rs`, so the revision it wrote is always recorded, and the next save is not refused for it.
  A refused save (`StoreError::Stale`) makes the tab stop writing (`stale` in `shared.rs`): every later keep is refused
  with `Stale` too, so nothing overwrites the other tab's data. Every path that meets `Stale` (a screen's write, the
  background check, Settings' leader update) sets `tab_stale` in `Services` (`Services::met`), which shows the stale
  banner (`crates/ui/shared/src/stale.rs`) in the top area until the page is reloaded; its Reload button reloads the
  page. The toast ("reload this tab", `tell_not_kept` in
  `save_notice.rs`) is left out while that banner is on screen (`stale_banner_mounted`); with none there it is told once
  per tab (`notice_due`). A store failure's English detail is logged, never shown. A save whose
  caller stopped waiting and failed is logged by the next keep, which fails only when its own save fails too (`settle`
  in `shared.rs`: a later save that wrote every byte makes the earlier failure moot). The browser tests are in
  `crates/platform/storage/tests/browser.rs`.

The UI (`crates/ui/*`) follows Dioxus's one-way flow. The app (`crates/app/timtapper/src/app.rs`) opens the database
once and provides `timtapper_ui_shared::Services`: the `SharedStore`, the settings, leader pictures, the leader update
and the share cards, the last four behind traits so tests wire stand-ins. A screen reads with `services.read(|store|
…)`, which subscribes it to the revision counter, and writes with `services.write(|store| …)`, which bumps it so every
reader redraws. The shell (`crates/ui/workspace`) provides the language, theme and mode (`Appearance`, three signals
remembered under `lang`, `theme` and `theme_mode`), the `Notifier` and the `Confirmer`, and the leader catalogue
(`provide_leaders`: a memo on the revision, so a screen of many tiles reads the catalogue once per change, each tile
through `use_leaders()`), and remembers the last tab under `tab`. The look is CSS: `crates/ui/shared/assets/shared.css` uses only the theme's variables (`--bg`, `--surface`,
`--surface-low`, `--surface-high`, `--surface-highest`, `--fg`, `--fg-muted`, `--outline`, `--outline-variant`,
`--primary`, `--primary-container`, `--primary-soft`, `--nav-indicator`, `--secondary`, `--tertiary`, `--error`,
`--error-soft`, `--success`, `--success-soft`, `--on-accent`, `--switch-off`), which the shell writes from `Scheme::css_vars` for the
mode, so a theme or mode change restyles without redrawing; System mode leaves the choice to `prefers-color-scheme`, and
the page root carries `mode-<mode>` for styles that preview other palettes. Each screen crate keeps its own stylesheet
(`crates/ui/<screen>/assets/<screen>.css`, exported as `<SCREEN>_CSS`), and the shell loads them all from the start, so
a tab opened for the first time is never drawn unstyled; a new screen's stylesheet joins that list in
`crates/ui/workspace/src/lib.rs`. The fonts and pictures a screen shows are bundled with `crates/ui/shared/assets/`
(copies of the root `assets/`, which the share cards use; a test fails when they differ). UI tests render components to
HTML with dioxus-ssr inside `timtapper_ui_shared::test_support::Harness` (feature `test-support`): a real SQLite
database in memory, settings in a map, and stand-ins for the network and the cards.

Tests: `cargo test --workspace`. The browser tests (`tests/browser.rs` in the crates `timtapper-storage`, `timtapper-prefs` and
`timtapper-catalog-fetch`) run in headless
Chrome: install `wasm-bindgen-cli` at the `wasm-bindgen` version in `Cargo.lock` (0.2.130:
`cargo install wasm-bindgen-cli --version 0.2.130 --locked`), unzip the chromedriver for your Chrome's version from
Chrome for Testing (`https://storage.googleapis.com/chrome-for-testing-public/<version>/win64/chromedriver-win64.zip`)
into `target/tools/`, then, with the wasm `CC`/`AR` variables above (the driver's path absolute: the runner starts in
each crate's folder):

```sh
CHROMEDRIVER="$(pwd -W)/target/tools/chromedriver-win64/chromedriver.exe" \
  cargo test --target wasm32-unknown-unknown -p timtapper-storage -p timtapper-prefs -p timtapper-catalog-fetch --test browser
```

Lint every target, since Android and web code doesn't compile on the host (the
web one needs the `CC_wasm32_…` variables above, the Android one `CC_x86_64_linux_android` and
`AR_x86_64_linux_android` pointing at the NDK's `x86_64-linux-android28-clang.cmd` and `llvm-ar.exe`):

```sh
cargo clippy --workspace --all-targets --features timtapper/desktop -- -D warnings
cargo clippy -p timtapper --all-targets --features timtapper/desktop,timtapper/test-driver -- -D warnings  # the driver
# Android: dx's debug build compiles the app with its desktop feature on too, a release (`--release`) with mobile
# only, so both are linted (desktop-only code is `not(target_os = "android")`; Android code names `dioxus::mobile`)
cargo clippy --workspace --exclude timtapper-leaders --exclude timtapper-sign --target x86_64-linux-android --features timtapper/mobile,timtapper/desktop -- -D warnings
cargo clippy -p timtapper --target x86_64-linux-android --features timtapper/mobile -- -D warnings
cargo clippy --workspace --exclude timtapper-leaders --exclude timtapper-sign --target wasm32-unknown-unknown --features timtapper/web -- -D warnings
# the model crates' property tests (proptest) run natively only, so their wasm lint leaves the tests out
cargo clippy --target wasm32-unknown-unknown -p timtapper-stats -p timtapper-backup -p timtapper-events   -p timtapper-catalog -p timtapper-catalog-fetch -- -D warnings
```

### Logging

`crates/app/timtapper/src/logging.rs` (with `logging/format.rs` and `logging/native.rs`) does what the Python app's
`core/logging.py` does:

- **Level:** `LOG_LEVEL` (`trace`, `debug`, `info`, `warn`/`warning`, `error`, any case), INFO when unset; a misspelt
  one means INFO and a warning naming it. It applies to the `timtapper*` crates; every other crate logs WARNING and
  above. A debug build also takes the value it was compiled with (`LOG_LEVEL=debug dx serve …`), since an Android app
  and a web page get no environment; a release reads only the run-time variable.
- **Line:** `2026-12-02 10:15:00 [INFO    ] timtapper.storage.write_round: round added event_id=3`: local time,
  Python's level names, the logger named after the crate and module (`timtapper_storage::write_round` reads
  `timtapper.storage.write_round`), then the message and its fields.
- **Where:** standard output (a release on Windows has no console) and, on Windows and Android, the file
  `<data folder>/logs/timtapper.<yyyy-mm-dd>.log`: a new file each day, the last 7 kept, for a person to attach to a
  bug report. On Windows that is `%APPDATA%\Breren\timtapper\data\logs`; on Android it is in the app's private files,
  reachable with `adb shell run-as com.breren.timtapper ls files/data/logs` on a debug build. The file opens only
  after the data folder's one-time move (an open file in the old folder would stop it); lines from before wait in
  memory (1 MiB at most) and go first. With no data folder the file is given up and the lines are dropped. The web
  logs to the browser's console.
- **Privacy:** lines never carry what a person typed (`Filters::for_log` says only whether there is a search, the
  share sheet logs the file's type and size, not its name). Folder paths are logged with the home folder written
  `~` (`logging/format.rs` rewrites `USERPROFILE`, `HOME` and `HOMEDRIVE`+`HOMEPATH`, with or without the drive, in
  any letter case and in the short 8.3 form; a home that is a whole drive such as `C:\` is left alone), so no account
  name.
- **Once:** a screen that can't read the database logs it once per failure, not at each redraw (`FailureOnce` in
  `crates/ui/shared/src/errors.rs`); a good read, or another error, makes the next one new. A refused save is logged
  by the code that tells the person, nowhere else.

`packaging/tests/test_data_folder_move.py` checks it in the real app: `LOG_LEVEL=debug` shows DEBUG lines, the move is
logged on standard output and in the file. It points `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY` at a closed local
port as an `http://` proxy, so the start-up leader check fetches nothing (reqwest honours them; ureq, the updater's
client, would ignore a `socks5h://` one, as it lacks its `socks-proxy` feature, and connect directly).

### About and licences

Settings › About (`crates/ui/settings/src/about.rs`) follows the global About standard: the app's mark, name and line,
`Version X · <platform> release` or `Built from source` (`AppFacts`, provided by the app from the updater's
`release_target`, or `TIMTAPPER_RELEASE_TARGET` compiled in on the web), the author, Breren's logo linking
breren.com, the app's licence, the fan-made notice (not affiliated with Bandai), and links to the source, the
releases, the changelog and CONTRIBUTING's "Reporting Bugs". What isn't Breren's is at the bottom of "Read the licence",
seen only once that is opened (`third_party.rs`): the Poppins, Material Icons, Fluent Emoji and Rust crates licences,
whose texts have to ship with the app, the card-art notice and the leader data's source. It was a Thanks section after
About until 2.3.1, and the user wanted it out of sight. Each licence opens in place (`licence_text.rs`). External links open in the system browser (Dioxus's navigation handler on Windows
and Android, `target=_blank` on the web).

- **Logo:** `assets/breren-logo.svg` is the company's file unchanged (the About test compares it when the `breren`
  site repository sits beside this one); `breren-logo-light.svg` and `-dark.svg` keep its shapes with one palette
  each, since an SVG picks its colours by the system's scheme and the app's theme can differ. The stylesheet shows the
  one for the brightness on screen (the root's `mode-*` class, and in System mode the platform's scheme or Android's
  `data-system`).
- **Licence texts** are assets in `crates/ui/settings/assets/licences/`, fetched when their section first opens, so
  none weighs on the start (the PayBack License alone is 125 KB): copies of `LICENSE`, Poppins' OFL, the Material
  Icons' Apache License 2.0 and the bye jester's Fluent Emoji MIT notice, and `rust-crates.html`, every shipped crate's
  licence by `cargo about` (settings and template in `packaging/licences/`: the release targets, no build or dev
  dependencies, our own unpublished crates left out; every licence met on 2026-12-07 is permissive or MPL-2.0).
  `packaging/tests/test_licences.py` fails while a copy differs from its source. After `cargo update`, a new
  dependency or a changed licence file:

```sh
cargo install cargo-about --locked --features cli   # once
python packaging/licences.py
```

### Quitting

Closing the window (its button, Alt+F4) and the Windows session ending both end tao's event loop; its last event
(`LoopDestroyed`, seen through `with_custom_event_handler` in `launch.rs`) runs `shutdown::run`, and so does restarting
into an update: the restart stops the background work the same way (`stop_then_start` in `updates/actions.rs`), then
starts the new program and exits at once. Background work on its own thread registers with `timtapper_lifecycle` with the flag it watches: the
update's download and install (`updates/work.rs`), the update timer (`updates/schedule.rs`) and the newer-data watch
(`updates/watch.rs`), which sleep on a `timtapper_lifecycle::Wakeup` until due, rung or quit (the timer also looks at the
clock once a minute, below), and the
start-up tidy (`updates/tidy.rs`). Quitting raises every flag, wakes every sleeper at once and
waits up to 1.5 s for the work to end: a cancelled download stops at its next read and may leave a partial file,
which the next start's tidy removes (an exe swap runs its two renames to the end; a kill between them is the one gap,
see [The updater](#releases)). Then the app logs `stopped`, or `stopped, with work still
running` naming what was cut off. The process is gone within 2 s.

What needs nothing: the database and settings are written on the UI thread, so a write ends before the close is even
handled, and each write is atomic (SQLite's transaction; settings and portraits go to a temporary file, then a
rename). The leader check is a future on the UI's runtime that ends with it, and the update checks wait on one timer
thread and the newer-data watch on one more, both of which end when the app quits (the same as the tidy).

A panic in any thread is logged, not lost: the app's panic hook (`logging/panics.rs`, installed first thing in `main`)
logs it on target `timtapper::panic` with its message and place, then the default hook prints it as before; a panic in an
updater thread is also logged on `timtapper::update` with its thread's name, and that thread's caller then says what stopped.

On Android the app never finishes its activity (the back button moves it to the background), so it is destroyed
only when the app is swiped away in Recents or Android destroys it: `MainActivity.onDestroy` calls the app's
`stopBackgroundWork` (JNI, `shutdown.rs`), then ends the process a few seconds later (below). The web has nothing
to stop: the database is saved after each write, and the page's fetches end with it.

`packaging/tests/test_shutdown.py` (marker `rust_windows`) runs the plain app (`packaging/tests/plain_app.py`) with the
leader check's download held open by a local proxy that never answers, then closes the window (posted `WM_CLOSE`: the
process is gone within 2 s, the log ends with `stopped`) or ends the session (`WM_QUERYENDSESSION` and `WM_ENDSESSION`
sent to each of its windows, as Windows does: `stopped` within 2 s).
`tests/rendered_rust/test_rs_android_system.py::test_removing_the_app_from_recents_stops_its_work_ends_it_cleanly_and_it_reopens_on_its_tab` removes the
app's task as Recents does (`cmd activity stack remove`) and finds `stopped` in its log file.
`crates/app/timtapper/tests/cli.rs` runs `timtapper --version`.

### Coverage and mutants

Three commands, one file of settings (`packaging/rust_coverage.toml`). They need `cargo install cargo-llvm-cov
--version 0.9.1 --locked`, `cargo install cargo-mutants --locked` and, for branches, `rustup toolchain install nightly
--component llvm-tools-preview`.

```sh
python packaging/rust_coverage.py lines      # every test under coverage, pinned compiler; fails under the line gate
python packaging/rust_coverage.py branches   # the same on nightly with --branch; fails under the branch gate
python packaging/rust_coverage.py raise lines   # after new tests: writes the whole-number total as the gate
python packaging/rust_mutants.py             # before each release: cargo mutants over the logic crates
```

- **Gates**: 77 % lines (2026-12-10), 77 % branches (2026-12-07). A gate only goes up (`raise` refuses a lower one). The
  two compilers count different lines as code, so the line gate is measured on the pinned one and the branch gate on
  nightly; never lower one to match the other. Each mode has its own target folder (`target/llvm-cov-stable`,
  `target/llvm-cov-nightly`): the report reads every test program in its folder, so a nightly run left in the pinned one
  skews the figure. CI runs `lines` in place of `cargo test`.
- **Left out**: whole files no `cargo test` can run (the entry point, the window's launch, the Save As dialog, the UAC
  helper, the real registry, the leader tool's command line), each with its reason in the file. Everything else
  counts, reached or not: most of what isn't is the app's wiring and the UI's event handlers, which the rendered and
  end-to-end tests drive. The figure was 89.7 % before the updater, the web release and the data folder's move came
  in; their logic has tests, their wiring doesn't.
- **A test that needs its own environment** (the data folder, the updater's debug overrides) runs its case in a
  child copy of its own test program with the variables set (`tests/environment.rs` in `paths` and `updater`):
  `std::env::set_var` is unsafe, and the workspace denies unsafe code. `share_sheet`'s own tests record shares
  through a dev-dependency on itself with its `test-driver` feature, and `storage`'s drive its probes the same way
  (`test-probes`); a build never turns either on (dev-dependencies' features reach only what tests build).
- **Mutants** run in a copy of the workspace (an interrupted run can leave a mutant in the source it runs in), three
  at a time, over the crates the file lists; every other crate is skipped there with why (the app's wiring, JNI, the
  Dioxus components: the rendered tests drive those). Nothing is narrowed with `--test`, so every test program of a
  mutated crate runs; narrowing would count a mutant another program catches as missed. A missed mutant gets a test,
  or goes under `[[mutants.accept]]` with why. A proptest failure's seed (`proptest-regressions/`) becomes a named
  test. `--file <glob>` (repeatable) mutates only matching files, to check new tests in minutes; a release needs the
  whole run. cargo mutants prints only the missed ones, so a quiet narrowed run is still working.
- **Accepted mutants** fall in three groups, each written in the file: code built only for the browser, Android or
  Unix (its own tests run there); a mutation that changes only what is logged; and an equivalent one no input tells
  from the code. Where a function has the same name in several `cfg` versions, the pattern names its line, so a
  moved line shows as missed again instead of hiding another mutant.
- **The first whole run** (2026-12-08: 2,484 mutants, 2 h): 405 missed. Most were rules tested only through another
  crate (cargo mutants runs the mutated crate's own tests): the event limits and checks, the round plans, the
  shared store, the catalogue's parsers, backups. Others were edges a `+` sign showed (`u32`'s parser takes it, the
  digit checks don't), and the share cards' 1-pixel layout mistakes, which the goldens' tolerance let through: they
  now compare exactly (`crates/model/share/tests/cards/compare.rs`). The leader tool's overlay maths is pinned by two
  exact goldens of synthetic cards (`crates/tools/leaders/tests/overlay.rs`).
- **The second whole run** (2026-12-10: 2,292 mutants, 3 h): 4 missed, 2,105 caught, 177 unviable, 6 timeouts.
  The four now have tests: two card goldens hadn't reached their case (8 rounds still fit at the largest row height,
  now 10; a 100-100 record still fit the summary at the largest size, now 200-200), and text exactly as wide as the
  room must fit whole (`crates/model/share/src/text/tests.rs`). A timeout counts as caught: the mutant made a test
  loop (`catalog/src/codes.rs`' bracket and code strippers returning a constant, the share text's size steps). Two
  earlier tries were stopped when the PC ran low on memory: run it with memory to spare.

### Releases

Every release carries these files, each with a `.b3` (BLAKE3, `b3sum --check` reads it) and a `.minisig` (minisign's
format, by the release key); one function names them all (`crates/platform/updater/src/target.rs`), and
`cargo run -p timtapper-updater --bin timtapper-asset-name -- <asset> [version]` prints a name for scripts and CI:

| Asset key                 | File                                              | Made by                                   |
|---------------------------|---------------------------------------------------|-------------------------------------------|
| `windows-x86_64-portable` | `timtapper-<v>-windows-x86_64-portable.exe`       | `packaging/windows/build-installer.py`    |
| `windows-x86_64-setup`    | `timtapper-<v>-windows-x86_64-setup.exe`          | `packaging/windows/build-installer.py`    |
| `android-<abi>`           | `timtapper-<v>-<abi>.apk` (arm64-v8a, armeabi-v7a, x86_64) | `packaging/android/build.py`     |
| `android-universal`       | `timtapper-<v>-universal.apk`                     | `packaging/android/build.py`              |
| `android-bundle`          | `timtapper-<v>.aab`                               | `packaging/android/build.py`              |
| `web`                     | `timtapper-<v>-web.zip`                           | `packaging/web/build.py`                  |

```sh
python packaging/windows/build-installer.py            # dist/: portable exe + installer, .b3, .minisig
python packaging/windows/test-installer.py             # install, reinstall, uninstall in a scratch folder
python packaging/windows/test-installer.py --over dist/timtapper-1.5.0-windows-x64-setup.exe  # from Python (v1.5.0's)
python packaging/windows/test-installer.py --over dist/timtapper-2.3.1-windows-x86_64-setup.exe  # from a 2.x one
python packaging/windows/test-installer.py --all-users …  # all users: from an administrator prompt
python packaging/android/build.py                      # dist/: three APKs, the universal APK, the AAB
python packaging/web/build.py                          # dist/: the site zip, .b3, .minisig (the site: target/web-site)
uv run pytest packaging/tests/test_web_release.py -m rust_web   # first visit, offline, a new release takes over
```

**The Windows release's assets** ride inside its exe. dx builds a desktop app as `timtapper.exe` with an `assets`
folder beside it (the stylesheets, pictures, fonts and leader portraits under their hashed names), and Dioxus serves
`/assets/…` from that folder; the portable exe is one file and the installer installs only it, so 2.0.0 and 2.0.1
shipped without the folder and ran unstyled (every stylesheet answered 404; the rendered tests' build sits beside its
folder, and on the build machine dx also falls back to the source paths, so nothing noticed). `build-installer.py`
now appends the folder to the exe after the path scrub (`packaging/windows/appended_assets.py`: the files, an index of
`<name>	<offset>	<length>` lines, the index's offset and length as little-endian `u64`s, then `TTASSET1`), and the
app serves `/assets/…` from its own file through Dioxus' `assets` handler, with each file's content type
(`crates/app/timtapper/src/bundle.rs`; leader pictures for share cards come from there too). A build from source has
nothing appended and serves the folder as dx made it. `packaging/tests/test_release_styled.py` runs the portable
alone in an empty folder and checks every stylesheet loads and applies, and a font and a portrait load; it fails,
not skips, when dx's folder isn't built. It also compares the names in `dist/`'s exe with dx's local folder, so with
CI's exe there, build the same version locally first (`build-installer.py --unsigned --out <scratch folder>`, which
leaves `dist/` alone). The names carry content hashes, so the checkout must be LF like CI's: on 2026-12-21, 97 files
here were CRLF on disk, unnoticed by `git status`, and four stylesheets got other names (`git ls-files --eol` shows
`w/crlf`; rewrite those files with LF).

**The web release** (`packaging/web/build.py`): dx's web build with the size profile `web-release` (`opt-level =
"z"`) and no debug symbols, the asset paths Dioxus keeps in the wasm scrubbed (`release_env.scrub`) before anything is
compressed, brotli and gzip copies beside every file that compresses (for a host that serves
them; GitHub Pages compresses by itself), and a service worker (`packaging/web/sw.js`, registered by `register.js` once the
first screen is drawn) that keeps the build for repeat and offline visits. A new release's worker installs on a visit
and takes over on the next one, which reloads once. It sits where the Python site's did, with the same cache prefix and
"activate" message, and drops the Python app's own cache, so Python visitors move over like to any new build; the data
stays in IndexedDB on the same origin. The page preloads the wasm beside the script, and has the start
screen's colour, light or dark, before the app is drawn (`START_COLOUR`, the colours of `packaging/android/start_screen.py`). At 18 Mbit/s a first visit is
ready in 1.02 s (2.7.0, median of ten, 2026-12-23; 2.6.0 beside it 0.94 s, its wasm being 90 KB smaller), against the
Rust slice's 1.47 s. The wasm dx hands over is already
optimised: dx keeps its own Binaryen in `~/.dx/tools` (`binaryen-129`), a second `-Oz` pass (Binaryen 134) took only
4.8 KB off 3.61 MB and 3.3 KB off the 1.30 MB brotli copy (2026-12-08), and dx's `[web.wasm_opt] level = "z"` changed no
byte; so the build adds neither. The browser tests reach only their own server: Chromium resolves no other host, since the
app's daily leader check would otherwise ask optcgapi.com and Limitless TCG from this machine.

**The Google Play bundle** is a build of its own: Google Play forbids an app to update itself
(https://support.google.com/googleplay/android-developer/answer/9888379). `packaging/android/build.py` builds the
libraries twice for each ABI: the APKs' know their ABI, so the updater fetches that APK, and the bundle's have the target
`android-aab`, which has no file to update from (`Target::update_asset`): no check, no schedule, no banner, and Settings ›
Updates says that Google Play updates the app. The bundle's manifest also goes without `REQUEST_INSTALL_PACKAGES`, which
every APK keeps; the build reads the merged manifest of each file and stops before signing one that is wrong. The
`.aab` of 2.7.0 and older has the updater and the permission: never upload one of those to Google Play.

To try the bundle on an emulator, take `bundletool-all-<v>.jar` from https://github.com/google/bundletool/releases (the
jar in Gradle's cache lacks its dependencies) and the bundle of a trial build
(`uv run python packaging/android/build.py 0.0.1 --unsigned`; it writes to `dist/`, so delete `dist/timtapper-0.0.1*` after):

```sh
java -jar bundletool-all-<v>.jar dump manifest --bundle dist/timtapper-0.0.1.aab            # no REQUEST_INSTALL_PACKAGES
java -jar bundletool-all-<v>.jar build-apks --bundle dist/timtapper-0.0.1.aab --output play.apks --mode universal
unzip play.apks universal.apk && adb -s emulator-<port> install universal.apk               # signed with the debug key
```

Offline, an APK's log shows its first update check failing seconds after the start (`timtapper.update: a source couldn't be
checked`); the bundle's app logs none (checked 2026-12-24 on Android 16).

Both build scripts give release builds `TIMTAPPER_RELEASE_TARGET` (so the app's updater knows which file is its own;
a build without it is a build from source and never offers updates) and `release_env`'s path remaps, refuse an
artifact that still names the builder, and `--unsigned` leaves the `.minisig` out for a local test build. The
installer (`packaging/windows/timtapper.iss`, Inno Setup 6) installs for all users by default since 2.8.0, into
`C:\Program Files\Timtapper` with administrator rights; its first question also offers this user alone, into
`%LOCALAPPDATA%\Programs\Timtapper` (the only default before). It has the Python installer's `AppId`, so it upgrades a
Python install in place, and any upgrade keeps the mode and the folder the copy has.
`timtapper --version` prints `Timtapper X.Y.Z`.

**The updater** (`crates/platform/updater`, wired in `crates/app/timtapper/src/updates.rs`): GitHub and GitLab are
asked at once for the latest release; every newer one with this target's file, `.b3` and `.minisig` is offered, newest
first (`check.rs`), and the install tries them in that order (`crates/app/timtapper/src/updates/fetch.rs`, the
`fallback::first_accepted` helper): an offer whose signature or hash is refused is set aside and the next one tried,
and only a refusal moves on, never a network, disk or cancel error; the banner names the version tried. The
signature's trusted comment (`timtapper-release-v2 version:<v> file:<name> blake3:<hash>`) must hold for a built-in
key before a byte of the file is fetched, and the bytes must match both hashes after. Windows swaps the running exe
(an all-users install through an elevated copy of itself, `--replace-installed <exe> <download> <blake3> <version> <file>`,
which checks the target is its own program and verifies the release signature again from `<download>.minisig`, since
the download folder is the user's to write; it trusts only keys compiled into it, never the environment, which a user
can set for the administrator's copy too: the built-in keys, or a debug build's compiled-in test key, `helper_keys`) and restarts; Android hands the APK
to the package installer through a `PackageInstaller` session (`packaging/android/UpdateInstaller.kt`), Android's
API for an app updating itself (renar-admin's way too); until 2.2.0 it opened the APK with `ACTION_VIEW`, as a browser
opens a download, and 2.2.0 then met Play Protect's "Harmful app blocked". The network config is dx's, untouched:
it allows plain HTTP only to 127.0.0.1, where Dioxus 0.7.10 sends every page update (`ws://127.0.0.1`); 2.3.0 replaced
it in releases with one allowing none and opened on a blank window, which only the release APK showed (the driven
build kept dx's), so `test_android_upgrade.py` runs on the very APK being released. Debug builds read `TIMTAPPER_RELEASE_TARGET`,
`TIMTAPPER_UPDATE_SOURCES=<github-url>|<gitlab-url>`, `TIMTAPPER_UPDATE_KEY` and `TIMTAPPER_UPDATE_DIR`, so tests run
it against a local server (`crates/platform/updater/tests/support/server.rs`); release builds ignore them. An
Android app gets no environment, so its debug build also takes `TIMTAPPER_UPDATE_SOURCES` and `TIMTAPPER_UPDATE_KEY`
as they were at compile time. A handed-over APK isn't deleted at once: Android's installer reads it after the
hand-over returns (deleting it made every update fail with "There was a problem parsing the package"); a later
start's tidy-up removes it once it is 40 minutes old. An elevated helper that outlasts its 10-minute wait may still be
copying its download, so that download is kept the same way (`HELPER_TOO_SLOW`, `crates/platform/updater/src/install.rs`). A download is written as `<name>.part` and renamed once
verified, so one cut off by a quit is removed at the next start whatever its age. A cancelled download is no error: the
state goes back to the offer (`settle` in `updates/work.rs`). A program that was replaced but won't start again is
`UpdateError::Restart`: the banner and Settings keep the new version in view, with the reason and "close Timtapper, then
start it yourself"; **Restart now** retries the start.

**When it checks** (`updates/schedule.rs`): 2 s after every start, whatever the last check said, then 1 h after an answer
and 15 min after a check that failed or found a release without this system's file yet (still going up). A timer's own
clock stands still while a phone or computer sleeps, so it goes by the wall clock too, looks at it once a minute, and at
once when the page is shown again (`updates/shown.rs`). A copy that can't open its data checks at once, tries again after 1, 2,
4… minutes (an hour at most) until a source answers, with the automatic check off and a skipped version too. A screen that says the data can't
be opened has **Check for updates now** (`UpdateLink`), which also forgets a skipped version, since Settings can't be
reached there. A check that is already running answers the schedule's, and only the newest one's answer counts. A driven build never
checks by itself: `packaging/tests/test_update_check.py` (`rust_windows`) starts the plain app against a local release
server.

The helper's failures that it survives (a copy it couldn't delete, a deletion Windows refused for the next restart)
go into the same report as its failure, `<download's name>.helper.txt` beside the program, and the app logs them (the
next helper deletes it, or the uninstaller). The helper writes only in the program's folder, never in the download
folder: any program of the person's can turn that one into a link after it was checked, and lead an administrator's
write elsewhere. It reads the download once into memory and writes only bytes it has checked. The helper's error
output carries the same lines on a console. An elevated update that fails with no report at all is logged as such. Its one step that
can't be atomic is the program swap (`install/swap.rs`): the program is renamed to `<exe>.old` and the verified copy
to `<exe>`, two renames, since Windows won't overwrite a running `.exe` in place. A power cut or a killed process
between them leaves no `timtapper.exe`, with the whole old program in `timtapper.exe.old` and the new one in
`timtapper.exe.new`; nothing in the app can start from that, so recovery is by hand: rename `timtapper.exe.old` back
to `timtapper.exe` (the old version), or install the release again (the new one is `timtapper.exe.new`). Before the
first rename the copy is whole and its hash checked, so a full disk or a failed copy never reaches the program, and
a failed second rename puts the old program back.

**The whole update, end to end** (opt-in; the first run builds for several minutes into `target/e2e`, apart from the
rendered suite's builds): a 0.0.1 build finds 0.0.2 on a local release server, downloads and checks it, and restarts
into it, as a portable copy and as an installed one whose installed-app record then says 0.0.2 (Windows), or through
Android's installer with the data kept (Android). The versions come from `TIMTAPPER_TEST_VERSION`, which only a debug
build reads at compile time (`target::VERSION`, used by `--version` too); the release is signed with a key made for
the run.

```sh
uv run pytest packaging/tests/test_self_update.py -m rust_windows                                          # Windows
uv run pytest packaging/tests/test_self_update_all_users.py -m windows_admin   # all users: answer Yes three times
uv run pytest packaging/tests/test_self_update_android.py -m rust_android                                 # Android
```

On a PC where Windows raises administrator rights without asking (`ConsentPromptBehaviorAdmin` 0, as on the
maintainer's), the all-users test shows no prompt at all. It first passed on 2026-12-21, once the helper took the
test's compiled-in key (`helper_keys`): until then it checked only the release keys and refused the test's update.

**Keys.** The two public keys are built in (`RELEASE_KEYS` in `crates/platform/updater/src/signature.rs`, the signing
key first, then the backup) and printed in the README. The signing key is to live GPG-encrypted in
`~/.release-keys/timtapper-release-signing.key.gpg` (decrypted only into the pipe), with a copy in the maintainer's
KeePass, and the backup key only in KeePass; until the maintainer confirms both are in KeePass (TODO.md, "Key
custody") both are still plain files in `~/.release-keys`, and releases are signed from the plain one
(`release_files.py` uses the `.gpg` file when it exists, else the plain one). Neither goes to CI or a forge. Sign by
hand with the pipe for where the key is:

```sh
files=$(ls dist/timtapper-<v>-* dist/timtapper-<v>.aab | grep -Ev '\.(b3|minisig)$')   # the eight files, not their .b3/.minisig
cat ~/.release-keys/timtapper-release-signing.key | cargo run -q --release -p timtapper-sign -- sign - $files       # until the .gpg exists
gpg --batch -q -d ~/.release-keys/timtapper-release-signing.key.gpg | cargo run -q --release -p timtapper-sign -- sign - $files
keepassxc-cli show -s -a Password <db.kdbx> "timtapper release signing" | cargo run -q --release -p timtapper-sign -- sign - $files
cargo run -q -p timtapper-sign -- verify $files         # against the built-in keys
```

A lost or stolen signing key: sign the next release with the backup, and in it replace the built-in keys with the
backup and a new key. Losing both means everyone downloads the next version by hand. Known limits: no operating-system
code signing (the first download is checked only by hand), no rollback.

**Releasing.** Bump the version and write its `CHANGELOG.md` section, then push the tag `vX.Y.Z`. GitHub's CI
(`.github/workflows/release.yml`) refuses a tag that isn't the workspace version or a version without a CHANGELOG
section (`packaging/release_notes.py`), builds the portable exe and the installer, runs the installer
test, builds the web zip and runs its browser tests, checks the `.b3` files with a pinned `b3sum` and attests the build;
a second job, the only one that may write a release, drafts the release `Timtapper X.Y.Z` with that section as its text. The release key and the Android upload key
never go to CI, so the maintainer does the rest, from the tag's checkout, in this order (`X.Y.Z` is the version):

```sh
# 1. the site to publish; it doesn't touch dist/, where a local zip would replace the attested one
uv run python packaging/web/build.py --root
# 2. CI's Windows and web files, checked, then signed
gh release download vX.Y.Z --dir dist -p "timtapper-X.Y.Z-web.zip*" -p "timtapper-X.Y.Z-windows-*"
(cd dist && b3sum --check timtapper-X.Y.Z-*.b3)
key=~/.release-keys/timtapper-release-signing.key       # with the .gpg: `gpg --batch -q -d $key.gpg` in place of `cat $key`
cat $key | cargo run -q --release -p timtapper-sign -- sign - $(ls dist/timtapper-X.Y.Z-* | grep -Ev '\.(b3|minisig)$')
# 3. Android: built, signed with the upload key, checksummed and signed with the release key. Never beside another
#    Gradle build (test_self_update_android.py builds APKs too): the second stops the first's daemon (2.6.0, "Gradle build
#    daemon has been stopped: stop command received"), another project's on the same Gradle version included: then set
#    GRADLE_USER_HOME to a folder of its own for this build. It compiles six libraries (each ABI for the APKs and for the
#    Google Play bundle): 46 minutes on 2026-12-24, with other builds running and CARGO_BUILD_JOBS=6
uv run python packaging/android/build.py
# 4. everything checked against the built-in keys
cargo run -q --release -p timtapper-sign -- verify $(ls dist/timtapper-X.Y.Z-* dist/timtapper-X.Y.Z.aab* | grep -Ev '\.(b3|minisig)$')
# 5. GitHub: the Android files and every signature, then out of draft
(cd dist && gh release upload vX.Y.Z timtapper-X.Y.Z-*.apk* timtapper-X.Y.Z.aab* timtapper-X.Y.Z-w*.minisig)
gh release edit vX.Y.Z --draft=false --latest
# 6. GitLab, from the same files: 24, each of the eight with its .b3 and .minisig
uv run python packaging/release_notes.py vX.Y.Z dist/notes.md
#    Read its exit code, never through `| tail`: for 2.9.1 it failed with only a blank last line to show. Then check that
#    the release holds all 24 files
(cd dist && glab release create vX.Y.Z --name "Timtapper X.Y.Z" --notes-file notes.md timtapper-X.Y.Z-* timtapper-X.Y.Z.aab*)
# 7. the site, on its Pages hosts
uv run python packaging/web/publish.py X.Y.Z
```

GitLab runs nothing: the checks run on the PC before every push to `main` or of a version tag, and on GitHub for pull
requests and by hand (`gh workflow run ci.yml --ref <branch>`); a tag runs only its Android job. GitLab's free compute minutes (400 a month for the whole account)
ran out twice in December 2026, and GitLab Pages needs them, so the copy of the site at ran-n.gitlab.io/timtapper stays
online as it was and no longer updates. Codeberg was dropped on 2026-12-23: its copy of the code and the site stays there
as it was, and nothing is pushed to it.

If Play Protect blocks a release as harmful (2.2.0's APK showed "Harmful app blocked" on 2026-12-14, same key, file
and permissions as 2.1.0; 2.5.1's universal APK did on 2026-12-21, opened from the phone's Downloads, with only "Got
it" to tap before "More details"), appeal it with "File a Play Protect appeal" on
https://developers.google.com/android/play-protect/warning-dev-guidance; the package has been registered with
Android developer verification since 2026-12-24 (below), which is meant to be the lasting fix. Since 2.3.0 the app installs its updates through a PackageInstaller
session (`packaging/android/UpdateInstaller.kt`), the API Android gives an app to update itself; 2.2.0 and older
still hand theirs to Android like a downloaded file (`ACTION_VIEW`), so their update to 2.3.0 may still be blocked
(install it from the release page then; their code can't be changed after the fact).

**Android developer verification** ties the package name and its signing key to a verified developer; certified phones ask
for it in some countries already, and everywhere from 2027 (the Play Console's own words). It is managed in the Play
Console, Manage account › Android developer verification; the separate Android Developer Console is only for developers
with no Play account. `com.breren.timtapper` was registered there on 2026-12-24, minutes after it was sent, with the
upload key's certificate: SHA-256 `d2a29d8e18dd95808f1e5f0b4d31de2b2a8bf130361be47cf1b75c9dbf67fd6d` (`apksigner verify
--print-certs` on any release APK). To prove the key, Google takes a tiny APK that is never distributed: a manifest with
only the package name, a label and `android:hasCode="false"`, and `assets/adi-registration.properties` holding the text the
page shows (it identifies the account, so it stays out of this repository). `aapt2 link` makes it (`-A` names the assets
folder), and `signing.py`'s `sign_apk` signs it with the upload key. Any other key an APK is signed with has to be added on
the same page, such as the one Google Play signs with once the app is there.

Rust's standard library has no file locks on Android (`File::try_lock` answers `Unsupported`), so 2.4.0 and 2.5.0,
which required the download's lock, fail every Android update with "the file couldn't be saved"; since 2.5.1 a
system without locks writes the download unlocked and the start-up tidy removes its partial file by age instead
(`crates/platform/updater/src/lock.rs`). Those two versions need the release page once. Run
`test_self_update_android.py` before every release: it was skipped for both, and catches this. It proves the update on
the emulator, which says nothing about Play Protect: no in-app update from 2.5.1 on a real phone had been seen yet on
2026-12-21, so look at the first one.

The release workflow runs the installer test with
`--over` the Python app's last installer (v1.5.0, pinned by its BLAKE3) and 2.3.1's (checked against its `.b3`),
after a fresh install into a folder of someone else's files that must keep them, then again for all users (the
runner is an administrator) over 2.3.1.

### Rendered tests

`tests/rendered_rust/` drives the real app as rendered, the same cases on three targets: the Windows build in its
WebView2 window (marker `rust_windows`), the web build in headless Chromium (`rust_web`) and the APK on an Android
emulator (`rust_android`). All three go through Playwright over the Chrome DevTools Protocol: WebView2's debugging
port, Chromium's, and the Android WebView's developer-tools socket forwarded by adb (through `rs_cdp_relay.py`, which
answers the one browser-wide call the WebView refuses). Input is posted to the page, never the person's mouse or
keyboard; state comes from the app, never from pixels. None of them run by default.

The app's `test-driver` feature (never in a release) makes this possible:

- it refuses to start on real data: on Windows without a `TIMTAPPER_DATA_DIR`, on Android unless it is the separate
  `com.breren.timtapper.driven` package, on the web unless it is served from this machine;
- it never goes online: the catalogue and the update check ask only `http://127.0.0.1:1`, a closed port, and log that
  (the leader check and "Update leaders" fail as offline ones do; a test's `TIMTAPPER_UPDATE_SOURCES` still wins), and
  `test_rs_shell.py`'s `test_a_driven_build_never_goes_online` checks every URL in the log is local; the rendered
  tests also cut the network (Windows: proxies at a closed port; web: local requests only; Android: airplane
  mode). Shares are recorded instead of opening a dialog;
- the Windows window is cloaked (painted, never on screen) unless `TIMTAPPER_SHOW_TEST_WINDOW=1`;
- `window.timtapperDriver({cmd})` answers commands (`appearance`, `reset` to the demo events, `clear`, `event`, `go`,
  `close`, `dialogs`, `shared`, `shared_file` for a recorded share's bytes, `real_share` to hand shares to the real
  platform sheet, `notices` (the system notices recorded: channel, title, text), `notice_real` to post them to the
  platform's own notifications, `front {on}` (whether the app counts as in front: true or false, null for the page's
  own answer), `permission_asks` (how often the notification permission was asked for, `timtapper-platform-notify`'s
  recorder under feature `test-driver`) and `#timtapper-state` holds the screen, its generation, the events, the
  language, theme, mode, the latest notice and a count of store writes, so a test can prove an unchanged field saved
  nothing (`crates/ui/workspace/src/driver/`). `reset` forgets the simulator's, the Stats lists' and the standings' settings too, and the
  live state of every event it deletes (an id can come back), so one test's settings never reach the next's pictures.

```sh
uv run python tests/rendered_rust/build_driven.py       # windows, web and android; or name the ones to build
uv run pytest tests/rendered_rust -m "rust_windows or rust_web or rust_android"
uv run pytest tests/rendered_rust -m desktop_real       # opt-in: real mouse and keyboard on a shown window
```

The tests run whatever `build_driven.py` last built and never rebuild it: run it again after every change and every
version bump. With an old build the About tests fail on the version, and other screens on their baselines.

The web tests use Playwright's own Chromium (`uv run playwright install --only-shell chromium`, once per Playwright
version), never the installed Edge: Edge's start loads a security enclave that stopped Windows 10 with a blue screen
(0x1A) twice on the maintainer's PC (2026-12-22 and 2026-12-23).

The Android target uses a running emulator, else boots the shared test phone `generic_phone_api34` (Pixel 7 shape, API
34, x86_64; `TIMTAPPER_AVD` names another) headless. That phone has a screen lock, PIN `1111` (other projects'
security tests need one; `TIMTAPPER_PHONE_PIN` for another phone's): after a boot its user stays locked, and no app
can start, until the PIN is entered, so `Phone.unlock` enters it, and the screen is kept on while the tests run (the
lock screen would take the touches; `close()` puts the setting back).

A freshly booted emulator's launcher often stops answering, and its "Application Not Responding" dialog then takes
the back key and the touches meant for the app: every later Android test failed after it. `tests/rendered_rust/android_phone.py`
closes another app's error dialog before each key and touch (`Phone.clear_way`, logged as a warning); one of the app
under test's own fails the test.

The Windows baselines are drawn at 96 DPI: WebView2 lays the page out at its monitor's scale whatever the tests
emulate, so the driver moves its cloaked window to a monitor at 100 % when it starts on a scaled one, and logs an error
when there is none (`crates/app/timtapper/src/driver/window.rs`). The emulator's system bars
differ by 8 px from one boot to the next, and the page takes the space between them (2202 or 2210 px), so the Android
driver sizes the display until that space is the 1080 × 2210 px the baselines were drawn at (`APP_AREA` in
`tests/rendered_rust/rs_android.py`, through `Phone.size_app`; `Phone.close` puts the size back). The status bar's height follows the camera cutout, which the emulator scales with the display's width (136 px at 1080 px, 119 px at 945 px). After `wm size` the cutout's inset in `dumpsys window displays` changes at once, but the status bar's own frame is animated over one to six seconds and passes through other heights meanwhile (measured 2026-12-22). Two readings half a second apart that agreed on the old height sized the display from it: the page came out 17 px off (2193 px for 2210) when reproduced, the same mechanism as the 19 px captures on some boots. `Phone._settled_bars` therefore waits until the status bar's frame has reached the cutout's inset (60 s at most, then it fails), and `bars_at` reads only the bars at the display's current width (`tests/rendered_rust/android_display.py`, with `cutout_top`; the settle is `Phone._settled_bars` in `tests/rendered_rust/android_phone.py`). The WebView's page is the display minus those bars, and its device size is not the display's: Chromium lays the page out in
whole dp and rounds that back up to device pixels. Measured on the 420 dpi test phone (2.625 px per dp) over 40 display
heights and two widths, the WebView is `ceil(ceil(px / 2.625) * 2.625)` px: 1080 px wide gives 1082, 945 px stays 945, and
the 2210 px height the baselines were first drawn at never comes out (the heights are 2205, 2208, 2211, 2213 …). So
`Target.resize` waits until the WebView is exactly that size in device pixels (`webview_px` and `_wait_for_layout` in
`tests/rendered_rust/rs_android.py`, no tolerance), and the baselines were redrawn at the 2211 px height this emulator always
gives. Before, a 2 dp tolerance let a WebView 1 px taller through. The New event button's "+" then sat at a fractional device
pixel and was drawn anti-aliased; on the emulator's default (host) GPU that anti-aliasing differed from one boot to the next
(72 or 73 px on the "+", in several full runs of the same code), so the emulator now boots with `-gpu swiftshader_indirect`
(software rendering: fewer differences between boots, not none; `Phone._boot`). The baselines were redrawn on that setting. A case that leaves a field focused made the page 48 dp (126 px) shorter for the next one
(measured once), so `Target.resize` blurs the focused field before it checks the layout.
The WebView's page is only found through its own target list: Playwright lists a browser endpoint's pages as they are when
it connects, and a page the WebView creates after that is never reported, so a cold start showed "the WebView shows no
page" with the page listed in `/json/list` (measured; the permission test's restart was one such start).
`AndroidTarget._wait_for_page_target` waits for a `page` target before Playwright connects.
Sticky hover: on a touch screen `:hover` stays on the last tapped element, so the event card a previous case tapped stayed
highlighted in the next case's picture (the events baseline, 296 781 px). The hover rules (`.card.pressable`, `.icon-button`,
`.leader-option`) apply only under `@media (hover: hover)` (`crates/ui/shared/assets/shared.css`), which a touch screen
does not match: a real phone no longer keeps a card highlighted after a tap either.
Fresh boots and the remaining flakes (2026-12-22). The phone driver is split: `android_phone.py` (the phone's
lifecycle and adb), `android_screen.py` (the display, the system bars, the captures) and `android_touch.py` (taps, drags,
keys and the accessibility lookup), with `Phone` mixing the last two in. A dark-mode change (`cmd uimode night`) takes the
navigation bar out of `dumpsys window` for a moment; the first read after it failed the whole Android session (193
errors), so `Phone._settled_bars` reads again until the bars show (`_bars_in`). The leader picker's back test waits for
the page's back bridge (`window.timtapperBack`) before it presses, and the activity logs the page's answer to each press
under `timtapper.back` in logcat. The permission test waits for the ask as a state (`wait_for_ask`). It was never asked
at all on the event screen's open: the follower slept up to `LIVE_EVERY` (three minutes) and the screen never woke it.
Now `LiveWatch` sends the follower a `Wake` (`crates/ui/tcg_plus/src/follow.rs`, provided at the workspace root by
`use_live_follower`, since a context a sibling provides is not visible to the router's screens), so the check and the ask
come at once. The back bridge is one owner per press: the event page installs `window.timtapperPageBack` while mounted
and the tabs' `window.timtapperBack` defers to it (`crates/ui/workspace/src/back/script.rs`). The New event "+" differed in one discrete state on about half the runs of the banner and filter screens
(72 or 73 px: its right bar one device pixel longer, the rest of the page the same); its cause is not found yet. A
failure now prints the page's layout with the diff (`LAYOUT_NOTE` in `tests/rendered_rust/rs_checks.py`: scroll, zoom,
the button's and its icon's boxes). Web: the repeat-visit test's server listened with socketserver's backlog of 5, and a
worker's install opens a burst of connections; the overflow waits for SYN retries, the likely reason one install took
over 30 s on the runner (not reproduced locally). The test server now listens with 128 and waits on the worker's state
(`controlled`, 120 s), naming the worker's states on failure.

`test_a_backup_goes_out_and_comes_back_in` failed once on Android on 2026-12-26: the system's file picker never handed the
file over. It passed five times out of five when repeated, so it was taken for a one-off and its cause isn't known; if it
comes back, look at the picker first.

The leader picker opens with its search focused, so on Android the keyboard is up and the first back closes only the
keyboard; the second closes the sheet (as in every Android app). Android calls the
keyboard up a moment before the keyboard takes back for itself, and a back in that moment closes the sheet at once, which
is why that test failed on some boots only: it now reads from the activity's log whether the page took the press
(`back_past_the_keyboard` in `test_rs_android_system.py`).
The web build's own server (`rs_web.py`) listens with a queue of 128 for the same reason as the repeat-visit test's: with
5, a stylesheet was sometimes refused and the page drawn without it.
The fake TCG+'s entered event (`fake_tcg_plus_answers.py`) is in 2036: on its own day the app imports it by itself, and a
past one is no longer entered. The line with the time a list was updated is painted grey in the captures, like the
version lines.

The logo's full-screen capture waits for the cheer to end on its own (no animation running or pending, checked after two frames), and no longer calls `finish()` first: the cheer starts a frame after the Champion is drawn, so a capture taken mid-cheer differed from the finished pose by 189 to 551 px. Its pictures moved by sub-pixel edges on Windows and web when that changed, and were redrawn. The Android back-key test waits the same way before it presses back: a press during the sheet's slide-in was not always answered, and the test now prints the app's log when a press fails.
The emulator's `am start -W` once waited 120 s for the first draw, so the driver starts the app without `-W` and waits for the WebView itself. The web's scrolled
screens moved by 1 px on 2026-12-08 and back on 2026-12-10 (the page's scroll offset, 264 against 265; same Edge,
no field trial involved, cause not found). Also on 2026-12-10 the Windows window began drawing the themed thin
scrollbar its CSS asks for, where the baselines of 2026-12-08 held WebView2's grey default (same WebView2 158).
The version lines (Settings › Updates, About) are painted grey in every capture (`VERSION_LINES` in
`tests/rendered_rust/rs_targets.py`), so a version bump changes no baseline; the tests read their text instead. They
are also kept to one line from `show` on (`PIN_VERSION_LINES`), not only in the capture: at 2.2.0 the Galician line
wrapped where 2.1.0's fitted ("2" is wider than "1" in Poppins), and a case that scrolls to the About card moved by
that line.

Every screen is compared with a reviewed baseline in `tests/rendered_rust/baselines/<target>/`, in light and dark, at
the narrowest window (360: the page gets 344 on Windows and the web, 360 on Android) and in the longest locales, and
every text on it must read at 4.5:1 (icons 3:1). After an intended visual change, rewrite them with
`TIMTAPPER_UPDATE_BASELINES=1`, look at every changed picture, keep them; `test_rs_checks.py` shows a broken baseline
fails. Colours meet the contrast rule by construction: `Scheme::inks` (`crates/ui/shared/src/legible.rs`) moves each
palette's secondary text and accents toward its text colour just far enough, and a unit test checks all eight themes in
both modes. The off switch's track and knob (`--switch-off`, `Scheme::boundary`) reach 3:1 the same way; the borders of
fields, segmented controls and outlined buttons are the palette's own outline by choice.

Dioxus 0.7 quirks these tests caught, to keep in mind:

- a `style: "..."` string that changes keeps or drops properties the new one doesn't name (and a `var()` inside a
  shorthand such as `background`): give changing values as per-property attributes (`background: "{fill}"`);
- `document::Style` is inserted once and never updated: the theme is a plain `style` element;
- `document::Stylesheet` adds a file's link once, on its first mount, and never removes it: a screen's stylesheet
  mounted with the screen arrives after the screen is drawn (an unstyled first frame), so the shell mounts them all
  at start (`test_every_screens_stylesheet_is_there_from_the_start_and_stays` checks they stay).
- the router keeps the page's one scroll position when it swaps screens (the desktop and Android web views; the
  web's history resets it): `crates/ui/workspace/src/scroll.rs` opens an event at its top and a tab where it was
  left;
- `key` counts only on the first node of an `rsx!` block: a keyed component deeper inside needs its own block
  (`{rsx! { Body { key: "{n}" } }}`).

A store that fails (a refused delete, a failed new event or round, a failed write) is covered by the SSR tests
instead (`crates/ui/events/tests/events/failures.rs`, `crates/ui/event/tests/event/failures.rs`): the storage
crate's feature `test-probes`, which the UI crates' `test-support` turns on and the app never does, adds
`SharedStore::fail_next(Write::DeleteEvent, StoreError::Database(…))`, and the next such write answers that
error and changes nothing. A database that can't be read is a real file whose table a second connection renamed
(`test_support::Unreadable` in `crates/ui/shared`).

Cases of the Python app's rendered suite (`tests/rendered/` up to 1.5.0) the Rust one doesn't port, and why:

- the date picker's zones and dismissal: the Rust app uses the platform's own date input, which draws outside the page;
- layout-only checks (sizes, gaps): the baselines cover them;
- the leader picker's asynchronous `on_pick`: the Rust picker picks synchronously.

Android's back button is the app's to answer: `packaging/android/MainActivity.kt` (copied over dx's own by
`packaging/android/activity.py` before Gradle runs) asks the page through `window.timtapperBack()`
(`crates/ui/workspace/src/back.rs`): an event returns to the screen before it, a tab says "Press back again to exit"
and a second press within two seconds moves the app to the background (the activity is never finished: tao
can't survive its activity being destroyed). The key arrives through the back dispatcher (`OnBackPressedCallback`):
an app targeting Android 16 gets no `KEYCODE_BACK`.

**API level.** dx 0.7.10 writes API 34 and the Android Gradle plugin 8.7.0; `packaging/android/sdk_level.py` raises
`compileSdk` and `targetSdk` to 36 and the plugin to 8.13.0 (Play Protect warns about apps more than two levels
below the phone's Android). From API 35 the app is drawn edge to edge, so `MainActivity` pads the page clear of the
system bars, a display cutout and the keyboard (which no longer resizes the window), and sets the bars' icons for the
phone's dark mode. Checked on 2026-12-13 on an Android 16 emulator (a second phone like the shared one, deleted after):
every rendered case passes, the screenshots differing from the API 34 baselines only by a few pixels of the newer
WebView's anti-aliasing (checked by eye).

Android destroys and recreates an activity for every configuration change it doesn't declare, and tao can't survive
that either: dx declares only rotation and the keyboard, so a SIM or network change, a new language, dark mode or the
font size aborted the app (seen at start on a freshly booted emulator, when the SIM's MCC/MNC arrive), and so did a
theme overlay (`assetsPaths`: new wallpaper colours, the navigation style, or Android's own just after a boot).
`packaging/android/activity.py` declares them all (`CONFIG_CHANGES`). Dark mode then needs telling: the WebView takes
`prefers-color-scheme` from the app's light theme, never the phone, so the page root's `data-system` carries the
phone's setting (the activity's `systemDark`, read at start by `crates/platform/android/src/system.rs`, written into the
page before it loads by `crates/app/timtapper/src/launch.rs`, and set again by its `onConfigurationChanged`), and System
mode's CSS follows it (`Theme::css`).
The bars take the start screen's colour for the phone's mode as the activity is created, set again on each change
(`MainActivity.paintBars`): the window keeps the background it opened with. `packaging/tests/test_android_start_colours.py`
records a cold start in each mode and checks every frame.

Android can still destroy the activity without a configuration change: swiped away in Recents, low memory, or
Developer options' "Don't keep activities". tao 0.34 can't outlive its activity: once `WryActivity.onDestroy` tears
it down, the app's threads abort on a destroyed mutex (seen 2026-12-08 on a removed task), and a second activity in
the same process would start the app's `main` again (tao's `create`, a SIGABRT). So one process runs the app once:

- `activity.py` takes tao's teardown out of the generated `WryActivity.kt`, and makes its calls into tao depend on
  `runsApp`, which `MainActivity.kt` answers: only the first activity of a process.
- `MainActivity.onDestroy` returns at once, stops the background work on a thread, and ends the process three seconds
  after that. Ending it inside the callback, as up to 2.7.0, meant Android never heard that the activity was destroyed:
  a second later it logged `Destroy timeout of remove-task` and ended the app by name, which by then was the app
  opened again, left on its start screen for good.
- An activity that finds its process used (the app opened again within those seconds, or a destroyed activity shown
  again) runs no app. Once the activity that did is destroyed and the work stopped (1.5 s at most: a process ended with a
  removed activity still in it brings back the timeout above), it opens `ReopenActivity.kt`, in a process of its own
  (`:reopen`): it ends the used process, waits until it is gone, and opens the app as its icon does, in a new one.

Checked on 2026-12-24 on Android 11, 14 and 16 emulators: 21 or more tries on each, 0 to 1.3 s after the removal (up to
3.8 s on Android 11, around the old process's own end), all opened with an empty crash log. `Destroy timeout of
remove-task` can still show in the log when the app is opened again at once on a slow phone: Android then spares the
old process, which already holds the new activity, so it does no harm.

The app then starts fresh on the tab last shown (saved on every tab change, `prefs::TAB`); an open event's screen is
not reopened. `tests/rendered_rust/test_rs_android_system.py` removes the app's task as Recents does: one case checks
"stopped" in the log, the process gone with none of its lines in `logcat -b crash`, and the app reopened on its tab;
the other opens it again 0 to 1.3 s after the removal. "Don't keep activities" itself couldn't be switched from adb on
the API 34 emulator (2026-12-08): after `settings put global always_finish_activities 1`, Home left the activity alive,
and the Developer options page opened as disabled.

The update and stale banners sit in each screen's sticky top area with the title bar (`.top-area`: the tabs' shell,
the event page and an event that can't be read), so they stay in view as the page scrolls.

Start-up, from launch to the events list, medians of five: Python 1.5.0 measured 2026-12-02 on Python-era data, the
first Rust slice the same day, and the 2.0.0 release builds on 2026-12-11 (Android on the `generic_phone_api34`
emulator, offline; the web throttled to 18 Mbit/s):

| Target                              | Python | Rust slice | Rust 2.0.0 |
|-------------------------------------|--------|------------|------------|
| Android, cold start                 | 2.95 s | 2.38 s     | 1.64 s     |
| Android, first launch after install | 28.4 s | 4.5 s      | 3.52 s     |
| Windows, cold start                 | 1.33 s | 0.43 s     | 0.58 s     |
| Web, first visit                    | 16.2 s | 1.47 s     | 0.91 s     |
| Web, repeat visit                   | 5.2 s  | 1.34 s     | 0.17 s     |

The 2.0.0 column comes from the release files in `dist/`, measured by tests that also fail when a time is no better
than Python's: `packaging/tests/test_start_time.py` (Windows: launch to the events list through WebView2's debugging
port, after a first start that makes the data folder; Android: the process start to the app's "ready" log line, both
on logcat's clock) and `packaging/tests/test_web_release.py` (the first and repeat visits, read
from the page's own clock: Playwright's `wait_for_selector` looks up to 0.5 s apart, and read a screen ready at 1.0 s
as 1.46 s); add `--log-cli-level=INFO` to see the medians. Run it with nothing else working: beside the Windows screen tests, 2.5.1's Android cold start read
7.5 s, and 1.45 s alone (2.5.0: 1.38 s; the limit is 2.95 s). The slice's Windows time
was taken another way, not kept; through the same test the release build's is the 0.58 s here.

## Tests

| Command | What runs |
|---|---|
| `cargo test --workspace` | every crate's tests: rules, storage on a real SQLite file, screens rendered to HTML, the cards against their goldens, the updater against a local release server |
| `python packaging/rust_coverage.py lines` | the same under coverage, failing below the line gate ([Coverage and mutants](#coverage-and-mutants)) |
| `bash packaging/ci.sh` | every check CI runs on this PC, in CI's order: the python checks, and on Windows the rust ones (below). Run it before pushing |
| `bash packaging/ci.sh rust` | the Rust job: format, clippy on Windows, Android and the web, rustdoc, `cargo audit`, every test under the coverage gate, and the test-driver build (the commands are in `packaging/ci.sh`) |
| `cargo test --target wasm32-unknown-unknown … --test browser` | storage, settings and the leader fetch in headless Chrome (above) |
| `uv run pytest` | the tooling's own tests (`packaging/tests/`, the docs' links, the licences, the screenshots) |
| `uv run pytest tests/rendered_rust -m "rust_windows or rust_web or rust_android"` | the app as rendered, on every target ([Rendered tests](#rendered-tests)) |
| `uv run pytest tests/rendered_rust -m desktop_real` | real mouse and keyboard on a shown window (takes over the input for a few minutes) |
| `uv run pytest packaging/tests -m "rust_windows or rust_web or rust_android"` | the release builds: installer, self-update, web release, data folder move, settings carry-over, shutdown, and the upgrades from Python 1.5.0 |
| `python packaging/rust_mutants.py` | the mutation run, in a copy (hours; before a release) |

The upgrade tests start from the last Python release's own files, kept outside the repository: its installer
(`test-installer.py --over …-setup.exe`), its x86_64 APK (`TIMTAPPER_PYTHON_APK`) and its web zip
(`TIMTAPPER_PYTHON_WEB`), by default the main checkout's `dist/timtapper-1.5.0-*`. The web one
(`packaging/tests/test_web_upgrade.py`) drives the Python site through Flutter's accessibility tree, loads Pyodide and
CanvasKit from their CDNs through Tor (`socks5h://127.0.0.1:9050`, which must run) and reaches no other host (its own proxy refuses
the rest: Playwright's headless shell ignores a proxy script and connects directly); a
timeout waiting for the Python site is usually Tor being slow, so run it again. The start time, Android upgrade,
styled exe and web release tests read the current version's files in `dist/` and `target/web-site`, so after a bump
they fail until those are built (Android and the site here, Windows by the tag's CI): run them before the draft
release is published. To test the attested web build, unzip CI's web zip into `target/web-site` before `-m rust_web`.
`test_release_styled.py::test_every_file_dx_built_is_inside_the_exe` compares the exe with this PC's `target/dx` folder,
so with CI's exe and an older local build it fails for no fault of the exe: compare the exe's index (`read_index`) with
the web zip's assets instead (the same 170 files in 2.9.1). Before a version bump every group above passes; `uv run ruff format --check . && uv run ruff check .` keeps the scripts
tidy and holds them to the same limits as the Rust code (`clippy.toml`): complexity 10, four arguments, 25
statements, three nested blocks (`[tool.ruff.lint]` in `pyproject.toml`; tests may take more fixtures).

**CI.** The checks are in `packaging/ci.sh`. Run it on the PC before every push to `main` or of a version tag; GitHub
runs it for pull requests and by hand (`gh workflow run ci.yml --ref <branch>`): `bash packaging/ci.sh python` (the tooling's
lint and tests, GitHub's `check` job) and `bash packaging/ci.sh rust` (GitHub's `rust` job:
format, clippy on Windows, Android and the web, rustdoc with warnings as errors, `cargo audit`, and every test under the
coverage gate). The workflow (`.github/workflows/ci.yml`) only installs the tools and calls the script.
GitHub's `android` job (Ubuntu), the only one that also runs at a version tag, runs `bash packaging/ci.sh android-build`: the release APK for every ABI, unsigned, signed
with a throwaway key made in the job (never the upload key), then `bash packaging/ci.sh android-check` on an API 34 x86_64
emulator (reactivecircus/android-emulator-runner): it installs the x86_64 APK and fails unless the first screen is drawn
(`packaging/android/first_frame.py`: at least 2 % of the pixels differ from the screen's commonest colour, with the app in
focus). A broken Kotlin file fails the build step. The job needs KVM (its udev step is in the workflow). The emulator
check isn't in `packaging/ci.sh` with no argument: it needs an emulator and the APK, so run it by hand only.
**Before you push, run `bash packaging/ci.sh` on this PC**: with no argument it runs the python checks and, on Windows,
the rust ones, the same commands in the same order as CI. It needs the Rust toolchain, `cargo-llvm-cov` 0.9.1 and
`cargo-audit` 0.22.2 (`cargo install … --version … --locked`) and an Android NDK under `~/Android/sdk/ndk` (or
`ANDROID_NDK_LATEST_HOME`). A tag runs the release workflow ([Releases](#releases)).

**Dependencies.** `cargo audit` fails CI on a known vulnerability. It still lists five crates as unmaintained or
unsound, all brought by Dioxus 0.7.10, which the app pins: `fxhash` and (at build time only) `rand` 0.7 through wry's
HTML parser on Android, `paste` (a compile-time macro) through the image crate's AVIF encoder the desktop crate
enables, and `glib` and `proc-macro-error` on Linux, which isn't a target. None is in reach of an attacker, and they
go when Dioxus drops them.

## Project layout

```
crates/app/timtapper/       the app: main per platform, logging, wiring, Dioxus.toml, the updater's UI work
crates/model/<domain>/      events, stats, catalog, backup, i18n, share (no Dioxus, no SQLite)
crates/ui/<part>/           shared (theme, controls, Services), workspace (the shell), events, event, stats, simulator, settings
crates/platform/<thing>/    storage, prefs, paths, clock, catalog_fetch, share_sheet, updater, lifecycle, android
crates/tools/               leaders (the catalogue builder), sign (release signatures)
packaging/                  build, release and coverage scripts per platform (android/, windows/, web/), their tests
tests/rendered_rust/        the app as rendered on every target, and the Android emulator driver
assets/                     fonts, leaders.json and portraits, the README's screenshots and badges, Breren's logo
docs/                       these guides, the design decisions, the README's logo
vendor/manganis/            Dioxus's asset crate, patched for 32-bit Android (PATCHED.md)
```

## README screenshots

```sh
python packaging/screenshots.py
```

Writes `assets/screenshots/<screen>.svg` from the reviewed Android baselines (`tests/rendered_rust/baselines/android/`,
listed in the script's `SHOTS`): each SVG holds the light and the dark capture, scaled to 540 px wide and reduced to
256 colours, and shows the one the reader's colour scheme asks for, on GitHub and GitLab alike (a `<picture>`
would show only the light one on GitLab). Run it after updating those baselines:
`packaging/tests/test_screenshots.py` fails while an SVG shows other pixels than its baselines. The SVGs are marked `-diff`
in `.gitattributes`.

The README's fixed badges are shields.io's output saved once in `assets/badges/` (GitHub's image proxy sometimes
timed out on shields.io); only the version badge loads live. To change one, fetch the new badge through a proxy
(`curl -x socks5h://127.0.0.1:9050 -o assets/badges/<name>.svg "https://img.shields.io/badge/..."`). The footer's
`assets/breren-logo.svg` is Breren's original logo, unchanged (the same file as the About section's).

### App icon

The logo is the Champion, a crowned card that won its match. `packaging/icons/logo.svg` is its source;
`uv run python packaging/icons/draw_logo.py` draws every file that shows it (share images' mark, which is the champion
alone, with no background and blue limbs that read on light and dark; the app's own champion, the same drawing in
`crates/ui/shared/assets/champion.svg` with each part that moves in a class of its own, which the app draws in place so a
tap can play his cheer; the README's logo and the two icon files) and is run again after a change to it
(`packaging/tests/test_logo.py` fails while one is out of date). Icons up to 32 px leave out the arms and
legs, which only blur there. The icon files are `packaging/icon.png` (1024 px, the logo on its blue background, small
enough for Android's adaptive-icon safe circle) and `packaging/windows/timtapper.ico` (16 to 256 px). dx gives
every build Dioxus' own icon unless told otherwise, so each target takes ours its own way
(`packaging/app_icon.py`):

- **Windows**: `[bundle] icon` in `crates/app/timtapper/Dioxus.toml` puts the .ico into the exe as resource 32512;
  the window and taskbar take it from there. The installer's shortcuts use the same file.
- **Android**: dx 0.7.10 writes its icon into the Gradle project on every build and reads no setting for it, so
  `packaging/android/launcher_icon.py` (called by `activity.py`) swaps in `ic_launcher.webp` per density (dx's own name,
  so dx overwrites it rather than leaving a duplicate) and an
  adaptive icon (`icon.png` as the foreground, on `#2F9BFF`).
- **Web**: `packaging/web/build.py` adds `favicon.ico` (the .ico) and a 180 px `apple-touch-icon.png`, linked from the
  page and kept by the service worker.

### Start screen

Nothing white shows before the first frame. Dioxus builds the desktop window hidden and shows it once the webview
has loaded, which brings it to the front; the page's first frame came a moment later, so 2.0.0's window showed white,
then empty. On Windows `crates/app/timtapper/src/start_window.rs` cloaks the window when it is built (DWM keeps it off
the screen while WebView2 paints it) and uncloaks it once the page has painted (two animation frames, at most 400 ms),
so it still comes to the front. If the page never says it has painted, the window is uncloaked after 8 s anyway (a
cold WebView2 can take more than 3 s; the release opens in about 0.6 s), and a failed uncloak is tried once more. The
webview starts in the opening theme's background in the mode it opens in
(`start_colour.rs`, which reads Windows' app dark mode for System). Showing the window only after the first frame
instead was tried and dropped: shown that late, Windows left it behind the window in front. WebView2 still shows
about 160 ms of its own near-black after the uncloak before the page (2.0.0: about 150 ms of white, then 250 ms of
near-black). A driven build that keeps its window cloaked handles it itself. On
Android `packaging/android/start_screen.py` gives the activity's window gruvbox's background, light or dark as the
phone is (a `-night` colour; the theme stays dx's light one so the WebView's colour handling doesn't change), which
Android 12's splash screen paints behind the launcher icon, and `MainActivity.kt` makes the WebView transparent until
the page paints. On every target the page starts hidden (a `<style>` in `launch.rs`'s `INDEX` and in the web page's
head, `packaging/web/build.py`'s `HIDE_UNTIL_STYLED`) and `shared.css` shows it: before, its first frame came before the
stylesheet, plain black text and bare buttons; a stylesheet that never loads shows it after 2 s.
`packaging/tests/test_start_screen.py` (`rust_windows`) checks the window is never on screen (shown
and not cloaked) before the page has painted; `test_android_build.py` checks the Android colours and that they match
gruvbox's.

`packaging/tests/test_exe_icon.py` (`rust_windows`) reads the icon back out of the built exe; the Android and web
parts are covered in `test_android_build.py` and `test_web_build.py`.

## Third-party art

The jester standing in for a bye's opponent is adapted from Microsoft's
[Fluent Emoji](https://github.com/microsoft/fluentui-emoji) "Joker" (MIT License, © Microsoft Corporation; the notice
ships as `assets/LICENSE-fluent-emoji.txt`, copied into the About section's licences).

The icons are Google's [Material Icons](https://fonts.google.com/icons), the same glyphs the Python app drew
through Flet: `packaging/icons/subset_icons.py` cuts the font Flutter ships (`bin/cache/artifacts/material_fonts`)
down to the names in `packaging/icons/icons.txt` and writes `crates/ui/shared/assets/fonts/material-icons.woff2`
and the constants in `crates/ui/shared/src/icons.rs`; the licence Flutter ships with the font travels beside it as
`material-icons-LICENSE.txt` (Apache License 2.0, its first line naming Google's copyright). To add an icon, add its Flutter name to `icons.txt` and run, from the repository root:

```sh
uv run --no-project --with fonttools --with brotli python -I packaging/icons/subset_icons.py <flutter>/bin/cache/artifacts/material_fonts
```

Without Flutter, Flet's desktop client carries the same font (`~/.flet/client/flet-desktop-full-<v>/flet/data/
flutter_assets/fonts/MaterialIcons-Regular.otf`) but not the `codepoints` list: copy the font into a scratch folder
as `materialicons-regular.otf` and write `codepoints` from its own glyph names (Flutter's names are the glyph names
without `_baseline`), one `<name> <hex>` line per codepoint from U+E000 up (done for `leaderboard`, `leaderboard_outlined` and `remove` on 2026-12-13;
every existing icon kept its codepoint).

## Schema

The database is at revision 0011 (`SCHEMA_REVISION`, `crates/platform/storage/src/store.rs`). Revision 0006 is the
Python app's; a fresh install creates the 0006 schema (`schema.sql`) and upgrades it at once, so a fresh database and
a migrated one are the same (`crates/platform/storage/tests/schema/upgrade.rs`).

- **Revision 0010** (`migrate_0010.sql`, `migrate::to_0010`, run after 0009 in the same open): the `user_edit` CHECK gains
  the match field `opponent_name` (the table is rebuilt, its deleted-marks triggers dropped and made again). A name the
  person types or changes on a round is marked, so a TCG+ refresh keeps it. A database at 0008 or 0009 goes through each
  revision in turn; a 0006 or 0007 one through 0008 first.

- **Revision 0009** (`migrate_0009.sql`, `migrate::to_0009`, run after 0008 in the same open): the kept TCG+ list's
  two tables, `tcg_plus_listing` (tab, TCG+ id, position, the list's title, organiser and start; keys (tab, id) and
  (tab, position)) and `tcg_plus_listing_tab` (tab, TCG+'s total, the read time). A cache of TCG+'s answers, not user
  data: no backup carries it, and sign-out clears it (`listing_cache.rs`, `shared/kept.rs`).

- **Revision 0008** (`migrate_0008.sql`, `migrate::to_0008`, run after 0007 in the same open): `event.finished`
  (0 or 1, default 0), set to 1 for every event dated before the local day of the upgrade (`to_0008` gets `today`); the
  `user_edit` CHECK gains the event field `finished` (the table is rebuilt; its deleted-marks triggers are dropped and
  made again). The day rule (`finish_past_events`, `day_rule.rs`) finishes past events still open, skipping the ones
  the person finished or reopened by hand (a `finished` mark); a typed event keeps only that mark.

- **The upgrade** (`migrate.rs`, `migrate_0007.sql`): foreign keys are off, the tables with new rules are copied into
  new ones and renamed over the old (a `DROP` with foreign keys on would cascade into the children), every row keeps its
  id, and the whole runs in one transaction with a foreign-key check before the commit. A row a new rule refuses (a name
  over 120 characters, a bad date, a code over its width, a flag other than 0 or 1, a round kind SQLite never checked)
  stops the upgrade: the error names the rule and the file stays at 0006. Nothing is dropped to make it pass.
- **Store (revision 0008)**: `event.store TEXT NOT NULL DEFAULT '' CHECK (length(store) <= 120)`. The migration moves a
  gathered event's notes into it, trimmed, when the notes never had a `notes` mark and fit 120 characters, and leaves the
  notes empty. It can't compare with TCG+'s organiser, which is not stored: a note that was the organiser always matches
  (2.6.0 wrote only the organiser there), a note the person wrote after an import is only ever changed by a `notes` mark.
  Imports write the organiser to `store` (`map_event`) and never to the notes; a `store` mark keeps the person's value.
  `EventStore::stores_used` feeds the suggestions (most used first, at most 20).
- **Provenance**: `event.source` and `match.source` (`manual` or `tcg_plus`, default manual), `event.tcg_plus_event_id`
  (unique: the import's dedup key), `event.refreshed_at`, `match.table_no`, `match.opponent_name`,
  `match.opponent_member` (personal data: never logged).
- **Leader to fill**: a non-bye round may have no opponent leader (`ck_match_bye_has_no_opponent` now reads "a bye has
  no opponent"). Only a gathered round can be left so; a manual round still needs one in the app. Stats count such a
  round in the records and no matchup; the share cards and round tiles say "Leader to fill".
- **Opponents** (`timtapper_stats::opponents`, the Stats tab's Opponents view): one row per person. `opponent_key` makes the
  identity: the round's member number when it has one; otherwise the folded name (`fold_name`: `fold`, trimmed and
  collapsed), joined to the member number when that name belongs to exactly one member number (`members_by_name`,
  over every event, so a filter never changes who a person is). Built on `matches()`, so a best of 3 counts once and
  byes and nameless rounds stay out. The view is not on share cards and its names are never logged; its search
  isn't kept, being a name. `timtapper_stats::arranged` searches, narrows and orders both this list and the matchups.
- **Tops you can reach** (`timtapper_ui_shared::Tops`, on the event's page and in the Simulator). What is certain comes
  from `timtapper_standings::reach` (the exact bounds), never from the simulation: a simulated 100 % reads "over 99 %". The estimate
  (`timtapper_standings::simulate`) plays the rest of the event up to 500 times, fewer for big fields
  (`MOST_RESULTS`), from the last standings table when there is one, in steps so the page stays live. The player's own
  chance is `general_chance` (their record mixed with 20 even matches) or, in a round whose opponent is known,
  `chance_against` (their record against that person mixed with 8 matches at the general chance); every other match is
  even. The mixing keeps a 1-0 from reading as a certain win; the text gives the chance used beside the win rate it
  comes from. A table's opponents' win rates are settled first (`Field::settled`): those opponents still play the rounds
  left, and as they stand after round 1 every winner would keep the 33 % floor for good. The bounds count every player
  in every round, so the page says they hold as long as nobody drops. The Swiss rounds stepped to on an event are kept
  with its player count (`EVENT_SWISS_ROUNDS`): another count brings the rules' number back. They are keyed by the event's
  id (`crates/ui/shared/src/event_rounds.rs`), so a merge moves them, and deleting the event or restoring a backup
  forgets them: a restored event could otherwise get another one's rounds.
  - An attempt that can't hold the record is thrown away, and its results count in the budget too. Without that, a record
    only one draw in many reaches froze the page: 0-8 of 257 players (the winless player of an odd field must get the
    bye) took 2.3 s, now 0.34 s.
  - Players tied on every tiebreaker are placed at random; counting them all below the player made small events' chances
    too high.
  - While a TCG+ event with a cut runs, its standings can be a round behind the one being played, so a round within the
    rules' number for the players still counts as Swiss (`swiss_rounds_of`, `crates/model/tcg_import/src/rounds.rs`).
- **Name suggestions** (`timtapper_stats::name_suggestions`, the round editor's "Opponent's name" list): the stored names
  (`EventStore::opponent_names`: name, member number, round count, byes out) grouped by the same `opponent_key`, the most
  played spelling shown, the most played person first, filtered by the typed text folded like `fold_name`, at most 8. The
  list is a datalist, so the browser filters it again by its own rules (not accent-insensitive). A name the person typed
  is `RoundChange.opponent_name`, trimmed (blank clears, past 120 characters refused), and marked `opponent_name`.
- **Marks**: `user_edit(entity, entity_id, field)`, one row per field the person changed on a gathered event or round
  (`event`: name, event_type, date, leader, notes, placement, players, dropped, set, finished; `match`: kind, best_of,
  opponent, opponent_name, notes, `results:N`, `turn_order:N` for games N = 1 to 3). Written only when a change really changes the value; a typed event gets only its `finished` mark (the day rule must
  leave a reopened one open), a typed round none. The triggers
  `trg_event_deleted_marks` and `trg_match_deleted_marks` remove a deleted event's or round's marks, cascades included.
  A TCG+ refresh (`merge_imported_event`) reads them and never writes them.
- **Per-game marks** (`user_edit.field`, item 41): a game's result is `results:N` and its dice and turn order
  `turn_order:N`; a hand result marks only `results:N`, a hand die roll only `turn_order:N`. A refresh writes each game's
  result unless `results:N` is marked, and its turn order unless `turn_order:N` is. Revision 0008 turns a 2.6.0
  `games` mark into `turn_order:N` for each game of the round (`migrate_0008.sql`); the v4 backup reader does the same.
- **Standings**: `standing(event_id, round_no, position, rank, …)`, keyed by `(event_id, round_no, position)`, not by
  rank: TCG+ can give two players one rank, and a membership number may be hidden. A round's table is replaced whole.
- **Rules the database keeps** (`ck_*` and triggers, tested in `tests/schema/`): the date's shape, name at most 120,
  card set codes at most 16 and leader codes at most 24 characters, `dropped`, `went_first` and `chose_turn` 0 or 1,
  at most 64 rounds per event (`trg_match_round_cap`), no game past a round's best of (`trg_game_past_best_of`), no
  best of shrunk over a game it still holds (`trg_match_best_of_over_games`; the write path drops those games first).
  A restore drops the round cap while it writes the backup's events, then puts it back, so a backup of an older
  database with more rounds still restores (`import.rs`).
- **Backups**: version 5 (`crates/model/backup`) carries the provenance, the marks, every saved standings table and
  each event's `finished`; versions 1 to 4 still restore (an older file's finished state is its date: before the day
  of the read). `parse_backup_on(data, today)` takes the day, so tests don't depend on the clock. A version 5 file is for
  this app: the Python app reads 1 to 3 only.

## Bandai TCG+

TODO 46 makes Timtapper an event companion for Bandai TCG+ (the official app's events, pairings and results); the
user chose to read first and write later, and to call TCG+ directly for their own account, one call at a time, with
a pause (TCG+'s firewall answers a Tor exit with a plain 403, and bursts trip it too). Bandai publishes no API: the
calls are the ones TCG+'s own website makes (`https://www.bandai-tcg-plus.com`; its script `/dist/js/bundle.js` names
them and the fields it reads, the API base is in `/js/api_url.js`). All are under
`https://api.bandai-tcg-plus.com/api/user/`, with the player's session token in `X-Authentication` and
`X-Accept-Version: v1`; answers are `{"success": …}` or `{"error": …}`. One Piece (English) is `game_title_id=4`:

| Call | Answer |
|---|---|
| `my/event?selected_tab=N&game_title_id=4` (`&past_event_display_flg=1` for tab 3) | the player's events (`events[]`: `id`, `start_datetime`, `timezone`, `event_series_title`, `title` (the event's own), `organizer_name`, `team_count`, `team_status_id`; `total`); tab 1 entered, 2 lottery (Japan), 3 history. Without the flag tab 3 answers `total` 0 |
| `event/{event}` | `event` (`event_series_title`, `event_title` (the event's own), `event_series_type`, `event_format`, `game_format_ids`, `entry_type`, `max_join_count`, `entry_fee`, `entry_fee_currency_code`, `organizer_name`, `start_datetime`, `timezone`, `no_use_tcg_plus`) and `count_applicants` |
| `pairing/{event}` | the round being played (live only): `match`, `opponent_name` (`BYE@@@…` a bye, `LOSS@@@…` a loss), `your_win_count`, `opponent_win_count` |
| `event/{event}/history` | the player's rounds: `rounds[]` (`round_no`, `table_no`, `opponent_users[]` with `player_name` and `membership_number`, `is_win`, `is_both_win`, `is_both_lose`, `is_win_ascendance`, `win_count`, `lose_count`, `draw_count`, `match_point`, `is_user_data_hidden`); `event.is_battle_royale` |
| `event/{event}/standing` | `event`: `round_no` and the rules (`is_best_of_one`, `only_swiss`, `only_bracket_single`, `is_battle_royale`, `use_percentage`), `rankings[]` (`rank`, `display_name`, W/L/D counts, `match_point`, `game_win_percentage`, `opp_match_win_percentage`, `opp_game_win_percentage`, `opp_opp_match_win_percentage`, `users[]`, `is_own_team`, `users_count`, `is_user_data_hidden`) |
| `ranking/event_result/{event}` | `rankings[]` of `{rank, users[{id, player_name, public_id}]}` |
| `event/deck/{event}` | `registered_deck` (`url_code`, `deck_name`) or `null` (events with deck registration only) |
| `deck/recipe?url_code=…&game_title_id=4` | `extra_deck`, an object or a list: the leader is the card with `type` "Leader" (`card_number`) |
| `profile` | `player_name`, `membership_number`, `country_id`, `user_game_title` |
| `register/refresh_token` | the new session token (text, or `token` in an object) |
| `POST match/{match}/result`, `PUT match/{match}/result/confirm` | reporting and confirming a result (the later, writing step) |

Percentages come as text with their `%` ("58.3%") and are read as fractions (0.583); counts come as text ("4").
Standings and results answer 400 `match_not_found` (`ECEventStanding001`) for an event the player didn't play.
Tiebreakers (checked against two real best-of-one Swiss tables on 2026-12-21): the order is match points, then OMW,
then OOMW; OMW floors each opponent's match-win rate at 33 %.

`crates/platform/tcg_plus` (`TcgPlus`, optionally through a SOCKS proxy) reads all of the above. Its API:

- `my_events(EventTab, Page)`, `event`, `pairing`, `history`, `standings`, `event_result`, `registered_deck`,
  `deck_leader`, `profile`, `refresh_token` (then `token()` gives the new one to store), `clear_block`.
- Errors (`TcgPlusError`): `SignedOut` (401), `NotPlayed` (400 `match_not_found`), `Blocked` (429, or a 403 page that
  isn't JSON), `Unsupported` (battle royale: detected, not misread), `Refused` (anything else TCG+ refuses),
  `Network`, `Unexpected` (an answer that isn't read).
- The pacer: every call waits its turn, one at a time, with a pause after each (`DEFAULT_PAUSE`, 2 s; `with_pause`
  for another, zero in tests). After a `Blocked` every later call fails at once for two minutes, or until
  `clear_block`, so an import stops at the first refusal and **Try again** works after a while on any screen.
- Logs go to the `timtapper::tcg_plus` target: the call's path (no query values), status and duration. The token and
  names or member numbers are never logged.
- The web build: the pause is the browser's timer and the duration its clock (`std::time::Instant` panics there);
  check it with `cargo check -p timtapper-tcg-plus --target wasm32-unknown-unknown`.

Tests run against a local server with anonymised fixtures in `crates/platform/tcg_plus/tests/tcg_plus/fixtures/`
(written by hand from the field lists above, with fake names and member numbers). Not yet confirmed against a
signed-in answer: the standings' W/L/D and `match_point` names, the refresh answer's shape, the recipe's card fields,
where `count_applicants` and `no_use_tcg_plus` sit, and the shape of `user_game_title`. The first sign-in (a past
event is enough) checks them before any screen uses the client.

### Sign-in and the token's store

`crates/platform/tcg_plus_session` (`timtapper-tcg-plus-session`) signs in and keeps the token. Its API:

- `sign_in(title: String, help: String, remembered_email: Option<String>) -> Result<Session, SignInError>` (async; runs
  on a thread of its own). `title` and `help` are the window's title and its one-line help, already translated
  (`window_title(tr)`, `window_help(tr)`). `sign_in_with(&SignInRequest)` is the blocking form the tests use.
  `Session { token, email }`: the token, and the e-mail the login page had when the window saw one. `SignInError`:
  `Cancelled`, `EngineMissing`, `TimedOut`, `EmbeddedRefused`, `Unsupported`, `Failed(String)`; `text(tr)` gives the
  screens' wording (en, es, gl). A web build answers `Unsupported`.
- `TokenVault::tcg_plus()` (or `TokenVault::named`): `load() -> Result<Option<Token>, VaultError>`, `save(&str)`,
  `forget()`. `Token`'s `Debug` prints `Token(<hidden>)`; `as_str()` is the only way to read it. `Session`'s `Debug`
  hides both fields.

**Windows.** The window is a child process of the app: `sign_in` starts the app's own exe with the argument
`tcg-plus-sign-in`, which `main` answers first thing, before logging or Dioxus start (`run_sign_in_child`). The parent
writes the configuration (title, help, URL, host, profile folder, hidden, remembered e-mail) as one JSON line on the
child's stdin; the child opens `https://www.bandai-tcg-plus.com/message` in a `tao` window with `wry` (WebView2). Once a
second it runs the observe script (`page.rs`, `observe_script`) and acts on its answer: the token (on TCG+'s host
only) ends the window; the login button's address (an `https` link to another host, on TCG+'s host only) is followed
once, to the login page; the e-mail field's value (on any other host) is kept for the answer. With a remembered
e-mail, the fill script (`fill_email_script`) puts it into the empty e-mail field of the login page each second. A
navigation to `accounts.google.com` or `appleid.apple.com` (`host.rs`, `REFUSED_HOSTS`) is cancelled and answered
`embedded_refused`. The child writes one JSON line on stdout: `token` (with `email` when one was seen), `cancelled`
(the window was closed), `embedded_refused`, `engine_missing` (no WebView2 runtime, checked with
`wry::webview_version`) or `failed`. The window title is the title and the help line joined by ` · `. The parent
stops the child after 10 minutes (`timed_out`).

**The login route (checked 2026-12-22 18:59, Madrid time).** TCG+'s own script, `https://www.bandai-tcg-plus.com/dist/js/
bundle.js` (one plain GET, no account, read as dev tooling from the developer's own connection), shows what its login
is. The login is not a fixed address: the `Login` component (`components/Login.vue`) calls
`GET {API}/api/user/login/link?json={"url": <the page>}`, takes `success.login_url`, and renders it as the button
`.btn-area a.btn.btn-primary` (`bnidLogin`). The route guard opens that login modal for a route with `requiresAuth`
when the person is signed out (`/message` is one, without `requireBnidToken`), and remembers the route to return to.
The return leg is `?code=` on the TCG+ page, then `POST {API}/api/user/login`. So the window opens `/message`, lets
TCG+ open its own login, and follows the button's address; the Bandai Namco ID host itself was not observed (the
`account.bandainamcoid.com` links in the bundle are the portal's links, not the login), so the host is not hard-coded.
The app never calls the login API itself. A TCG+ single-page site answers every path with its page, so a 404 fallback
is not needed. The WebView2 profile lives in `%APPDATA%\Breren\timtapper\data\
tcg_plus_sign_in`: cleared before each sign-in, and removed after the answer, so the session stays only in the vault.
The child logs navigations as URLs without their queries, and the parent forwards those lines to the app's log
(`timtapper::tcg_plus::sign_in`).

The token goes to Windows Credential Manager as a generic credential, target `timtapper/tcg_plus_token`, persisted for
this user on this machine (`CRED_PERSIST_LOCAL_MACHINE`).

**Android.** `packaging/android/TcgPlusSignIn.kt` shows a full-screen `Dialog` over the activity: a header (title, the help
line and a close mark) and a `WebView` with JavaScript and DOM storage on. It runs the same observe and fill scripts,
follows the login button once, and answers `embedded_refused` from `shouldOverrideUrlLoading` for the refused hosts. Before the window opens, TCG+'s own storage and
cookies are cleared (never another site's): the first page is cleared with a script (`localStorage` and
`sessionStorage`) and opened again, since clearing the storage natively is asynchronous and the page would read the old
token first; the token is asked for only from that second page on. After the answer or the close the site's storage
and cookies are cleared again. Rust starts it
through `MainActivity.tcgPlusStart(config)` and polls `tcgPlusPoll()` every 300 ms; `tcgPlusCancel()` closes it at the
timeout. Back and the close mark answer `cancelled`. The answer is the same JSON line as on Windows.
`packaging/android/TokenVault.kt` keeps the token (and the remembered e-mail, under its own name) encrypted with an AES-256/GCM key in the Android Keystore
(`timtapper.secrets`), in `noBackupFilesDir/secrets/<name>.bin` (12-byte IV, then the ciphertext), so neither Android's
backup nor a device transfer carries it. Both files are copied beside `MainActivity.kt` by `activity.py`.

**Notifications.** `packaging/android/LiveNotifier.kt` posts on the "Live events" channel (created on API 26 and later;
a plain notification before that) with `Notification.Builder` (no AndroidX), and a tap opens the app's launch activity
in its own task. `MainActivity` answers `notifyPost`, `notifyPermitted`, `notifyEnabled` and `notifyRequest` for
`crates/platform/notify/src/android.rs`. `POST_NOTIFICATIONS` is declared in the manifest by `activity.py`
(`add_notification_permission`, its own step so a manifest patched earlier still gets it) and requested at runtime
on API 33+ only when the person turns live notices on; the API 24 minimum is kept.

The Windows toast test (`crates/platform/notify/tests/windows_toast.rs`) returns early when `GITHUB_ACTIONS` is
set: GitHub's Windows runners run jobs as a service with no user desktop, where every toast is refused with "Element
not found" (2.6.0's first release run). It runs on every developer machine.

A Windows app id that no toast has registered yet answers "Element not found" to the notifier's setting check, while its first
toast is accepted: `toast.rs` (`check_setting`) lets that through and leaves the verdict to `Show`. Only a refusal, or
notifications switched off, fails before the toast.

**Remembered e-mail.** Settings › Bandai TCG+ (signed in) has "Remember my e-mail on this device", off by default,
kept in the setting `tcg_plus_remember_email`. The app's `RememberedEmail` (`crates/app/timtapper/src/tcg_plus/email.rs`)
keeps the address in the secret store under its own name (`tcg_plus_email`, Credential Manager / Android Keystore),
never in the settings. The address a sign-in saw is held in memory until the switch is turned on, so turning it on right
after a sign-in keeps it; turning it off forgets it at once; sign-out forgets it. Only the e-mail is ever kept.

**Tests.** Unit tests: the answer protocol (`answer.rs`, including the e-mail and `embedded_refused`), the observe and
fill scripts and the observation's parsing (`page.rs`), the host helpers and the refused hosts (`host.rs`), the config
(`request.rs`), the token's `Debug`. Windows integration tests (`tests/session`, feature `test-host`, the test host is
`timtapper-tcg-plus-session-host`): a hidden window signs in on a page served from `127.0.0.1` that stores the token,
and the token comes back; a page that leaves for Google ends the sign-in with `EmbeddedRefused`; a page that never
signs in times out, and the profile is cleared; the Credential Manager
round trip (save, replace, read, forget, nothing left) on a test-only name. Set `TIMTAPPER_SHOW_TEST_WINDOW=1` to
see the window. The driven build (`tests/rendered_rust/build_driven.py`) runs one check on Android and Windows when a
file `tcg_plus_check.txt` is in the data folder: `url=`, `host=` and `timeout=` lines. The app writes
`tcg_plus_check.out` (the sign-in's outcome, the token's length only, and the vault's round trip) and removes the
trigger first.


### Upcoming events and store places (item 55)

- **The search call:** `GET /api/user/event/list` on TCG+'s API (`TcgPlus::search_events`, `answers/event_list.rs`), with
  `game_title_id=4`, `current_lat`, `current_lng`, `start_date`, `end_date`, `limit`, `order=1`, `distance` and `offset`.
  It is public: no `X-Authentication` is sent, and a 401 on it is a refusal, never an expired sign-in
  (`transport.rs`, `Auth::Public`).
- **Paging:** the offset advances by the items TCG+ sent (`EventListPage::received`, online and cancelled ones included),
  never by the events kept, so a short page can't skip events. Pages hold 50; the search stops at TCG+'s total, at an
  empty page, when no total is given, or after ten pages (`timtapper-tcg-importer`, `search.rs`).
- **Departure from the item:** TCG+ gives no count of places taken, only `max_join_count`, so the tab shows the capacity
  ("32 places"), and a hidden capacity shows nothing.
- **Logging:** the query (coordinates, dates, radius) is never logged; the log has the path, the status and the counts.
- **Store places:** an import or refresh that gives the organiser's place (`event_place_geo`, which the import reads
  from the event's details) writes `store_place` (schema revision 0011, `migrate_0011.sql`), keyed by the store name as
  `event.store` holds it. The Upcoming search centres on the stores of the person's imported events that have a place,
  most played first (`store_place::centres`). Nothing is deleted with an event; a place is replaced by the next one
  TCG+ gives for that store.
- **Upcoming's choices** are saved: `tcg_plus_upcoming_store`, `tcg_plus_upcoming_km` (5, 10, 25 or 50) and the tab last
  open (`tcg_plus_tab`).
- **Schema note:** `migrate_0011.sql` is numbered 0011 while item 47's 0010 was not in main. When 0010 lands, the chain
  becomes 0010 → 0011.

### Importing TCG+ events (`timtapper-tcg-import`, `timtapper-tcg-importer`)

**Mapping** (`crates/model/tcg_import`, pure): `map_event(&TcgEvent, known_leader)` gives an `ImportedEvent` with the
counts of skipped and contradicted rounds; `standings_of(rows)` gives the `StandingRow`s. The input is the mapping's own
plain types, so the model depends on no client: the importer converts the client's answers.

- **An event with no series title** (a Treasure Cup by a big organiser, seen live on 2026-12-24) goes by its own title:
  `title` in the lists, `event_title` in the details (`series_or_own`, `crates/platform/tcg_plus/src/answers/fields.rs`).
  Type and name follow from it as from a series title, which wins when both are given. An event stored before the fix
  gets them at its next refresh.
- **Series title → event type**: the first rule that matches, in TODO 46's order, case-insensitively, each pattern
  starting a word (so "national" is not inside "International"). A blank or unknown title is `other`. "world" also
  matches "Worldwide": a known gap.
- **Name** (`short_name`, `src/short_name.rs`): the series title without what the card or the list already says, as
  whole words, case-insensitively: the game (`ONE PIECE CARD GAME`, `ONE PIECE`, `OPCG`, `OP`, `Card Game`); the type's
  phrase that `type_key_of` matched, plus its plural (`Regional`, `Store Tournament`, `Release Event`), and
  `Heroines Battle`; the filler (`for Stores`, `Event`); the regions and languages in brackets (`Europe`, `EU`, `EN`,
  `ENG`); the dates (English month names and abbreviations, uppercase too, `2026`, `12/20`, `26-27`, `September-October`);
  the set codes (`OP-18`, `ST-31`, `EB-05`, `PRB-01`, `LD-01`, the season `CS26-27`); `Season N` with its number; and the
  ordinal noise (`Vol.N`, `#N`). Brackets (`[]`, `()`, `【】`) and separators (`|`, `~`, `&`, `,`, `;`, `:`) split words,
  and empty ones go. What is left with three letters is the name, in TCG+'s capitals (`Regional Madrid December 2026` gives
  `Madrid`). Nothing left: the store's name (TCG+'s organiser), else the type's own words from the title. Gap: a type
  word that is only a prefix of a word (`Worldwide`) stays. Checked against the user's 355 past events on 2026-12-22
  (58 distinct series titles, read once and not kept): every pattern above is in them; the titles themselves are not
  in the repository. A rename happens at the event's next refresh, where its name is still TCG+'s (a name the person
  typed is kept). At most 120 characters.
- **Stage** (`crates/model/catalog/src/stage.rs`): the event's set with its stage, OP18.1 after OP18's structure decks. `stage_on(day, set, releases)`
  counts the distinct release days of the prefixes in `STAGE_PREFIXES` (`ST` only, so EB and PRB don't count, by decision) that
  fall after the set's release, on or before the day, and before the next main set's release. It is derived, never stored, so a
  corrected release date fixes every event. No ST date known or no set date: no stage (plain code). `Filters::stage` narrows
  with it; `filter_events` takes the stage of each event, so the stats functions take events already narrowed by it.
- **Set**: the set its day falls in, from the catalogue's sets and release dates (`set_on`, as for a hand-made event;
  `map_event`'s third input). A day before every set has none. The start-up backfill (`src/tcg_plus/sets.rs`) fills the
  imported events with no set and no `set` mark (`EventStore::fill_set_code`: no mark is left); a set the person set or
  cleared is never filled.
- **Date**: the first ten characters of `start_datetime`, read as the event's local day. Only the anonymised fixtures
  (an `Asia/Tokyo` event) have been read; whether TCG+ writes the player's European events in local time is **not
  confirmed**: the first real import checks it. No timezone database is used; a UTC answer would need converting. No
  start date refuses the event (`MapError::NoDate`).
- **Store**: kept in the event's notes (the event has no store field). A refresh doesn't write notes the person edited.
- **Players**: the standings' rows, else the applicants. **Placement**: the own row's rank, only once the event is over
  (a running table is a standing, not a result), and only when it fits the field.
- **Finished**: the final results (`ranking/event_result`) are out; a refusal of that call reads as not out yet. The
  event's `finished` follows it (item 40): an import or refresh sets it from the outcome (a running event is open, past
  midnight too), a hand Finish or Reopen is kept (`finished` mark), the day rule skips imported events, and the live
  follow-up stops once the event is stored finished.
  (unverified on a running event). **Dropped**: only in a Swiss-only event, over, with fewer rounds than its Swiss
  count. In an event with a top cut the count is not verified, so a player out of the cut is never read as dropped.
- **Stages and kinds**: the standings' `only_swiss` / `only_bracket_single`. In a mixed event, rounds past the
  standings' `round_no` are top cut (while it runs, past the rules' number too, as the standings can be a round behind): **unverified** (is `round_no` the Swiss count or the total? to check at a Regional
  with a cut). Without standings every round is Swiss.
- **Games**: best of one when the standings say `is_best_of_one`, else three; without standings, three when a round
  has more than one game. TCG+ gives counts, not order: wins are written first, then losses and draws. The round's
  result is TCG+'s `is_win`: a missing game is added as that result says (an automatic loss has no counts), and counts
  that give the other result are replaced by games of TCG+'s result (`contradicted_rounds`). A hidden round with no
  result has no games: it is not a loss. Draws count as losses.
- **Byes**: `is_by_win` or `BYE@@@` is a bye (kind `bye`, no games, a win). `LOSS@@@` is a loss with no opponent.
  A round with no usable number, or a number already seen, is skipped and counted.
- **Standings table**: rank from TCG+ (the position when none); rates as percentages with one decimal (TCG+ gives
  fractions); a hidden name is an empty text; `ogw` is the opponents' game-win rate.
- **Leader**: the registered deck's leader (`deck/recipe`, the `Leader` card), kept only when the catalogue holds the
  code: the store refuses an unknown leader, which would refuse the whole event.

**Store writes** (`timtapper-storage`): `merge_imported_event` writes what the person didn't change (`user_set`) and
adds rounds the event lacks. A round the person added by hand (`source = manual`) is never written over, even where
TCG+ has a round with the same number, so that TCG+ round is not imported (a known, rare limit). A new round after
gathered ones takes the next number after the last (`MAX(round_no) + 1`), so a gap in TCG+'s numbers is kept and
nothing collides. Deleting a round renumbers the later ones with their saved standings, so before a refresh `realign.rs` puts
the rounds back on TCG+'s numbers: each is recognised by its opponent (member number, else name) or as a bye, and one met
twice by the order of the rounds, so what the person entered stays with its opponent. One that can't be recognised (a round
added by hand) moves with the round before it.

**Linking a hand-made event** (item 48, `link_imported_event`; item 49, `merge_into_manual`): one transaction in
`crates/platform/storage/src/write_link.rs`. The event's filled fields (name, type, date, and each optional field the
person set) and the round parts they filled (opponent, the name they typed for them, notes, a result TCG+ doesn't give, turn order and dice) are
marked in `user_edit` first, then TCG+'s values are written with `EventChange::from_import` and the usual round merge,
so a later refresh finds nothing it may not write. What the person entered on a merged copy fills what the hand-made event
lacks and keeps its marks, notes of both are kept, and a round they added by hand on it stays theirs (`carry_over`). The
event takes TCG+'s id and source; the rounds become TCG+'s.
Candidates are the hand-made events of the same day (`candidates_for`), ranked in `crates/model/tcg_import/src/link.rs`
(`rank_candidates`, `link_changes`). The importer (`crates/platform/tcg_importer/src/ask.rs`) answers an import with
`ImportAnswer::Ask` when a candidate exists and stores nothing; the mapped event waits in `Importer::pending` so the
answer (`link`, `import_new`) makes no TCG+ call. An event already stored under its id is refreshed, never asked about.
The event menu's merge (`crates/ui/tcg_plus/src/merge_copy.rs`, `MergeCopyPanel`, opened from `crates/ui/event`'s ⋮ menu)
calls `Command::MergeCopy` (owner, `owner_merge.rs`: both snapshots kept for Undo, then `merge_into_manual`). The
possible duplicates are pure (`crates/model/tcg_import/src/duplicates.rs`: same-day imported and hand-made pairs, minus
the remembered "not the same" pairs in `TCG_PLUS_NOT_SAME`, `imported:hand-made,...`); the Events list computes them
over the whole store (`crates/ui/events/src/list.rs`) and shows the tag on both cards. Import all sets aside (never
queues) a listed event whose start day has a hand-made event (`possible_twins`, `crates/platform/tcg_importer/src/browse.rs`):
it goes to the check list (`Importer::checking`, saved through `Queue::save_check`, settings key `TCG_PLUS_CHECK`), is
marked `TcgRow::check`, and From TCG+ shows it as "Check these"; a successful import, merge or keep removes it
(`Importer::check_done`).
The undo is a snapshot (`EventStore::snapshot`, `restore`: the event with its rounds, games, marks and standings,
written back under its own id), kept by the owner (`owner_merge.rs`) until the next link. Import all still creates
(item 49 changes that).

**Importer** (`timtapper-tcg-importer`): the calls are the client's (paced, one at a time). Optional parts (the final
results, the registered deck, its recipe) that TCG+ refuses are left out and logged by kind; a block, an expired
sign-in or no network stops the import, as does any other failure of a call the event needs. The player's history
and standings: `NotPlayed` leaves them out, any other refusal skips the event.

- `connect(&dyn TokenVault, base, proxy)` makes the client from the saved token (`SignedOut` when there is none).
  `TokenVault` is `load` and `save` (the sign-in's secret store). `TokenVault::save` is called after a renewal.
- `Importer::new(tcg, vault, queue)`, then `.with_leaders(|code| …)` (the catalogue's card codes) and
  `.on_progress(|&Progress| …)`. `canceller()` gives a `Canceller` that stops a run before its next event.
- `listing(&store)`: the entered and past events, each marked `imported`; pages until TCG+'s total.
- `import_one(&store, id)` creates or merges the event and saves its standings under the round they are (`Imported`
  says what happened). `refresh(&store, event_id)` does the same for a stored TCG+ event.
- `queue_unimported(&store)`, `run(&store)`, `resume(&store)` (clears TCG+'s block, then runs), `import_all(&store)`.
  A run takes one event at a time and ends in `RunState`: `Finished`, `Cancelled`, or `Stopped(ImportReason)`. A stop
  keeps the event at the head of the queue for a resume: `Blocked`, `SignedOut`, `Network`, `NotKept`. After a
  `SignedOut` stop, sign in again, then `replace_client(connect(…))` and `resume`. Any other failure skips the event
  and counts it.
- A 401 renews the sign-in once (`refresh_token`), saves the new token through the vault, and retries the call.
- `Queue` (`load`, `save`) is the app's storage of the queued ids: `encode_ids` / `decode_ids` for a text store.
- `ImportError::reason()` gives the `ImportReason` for the screen; `ImportReason::label(tr)` gives its sentence in the
  reader's language (en, es, gl). Nothing else reaches the screen: the error's text holds TCG+'s words.
- `Shared` is the store the importer writes to, lent for one call: `with(|store| …)` and `keep()` (the browser's copy).
  `SharedStore` (the app's handle, clones share the database) and `RefCell<E>` implement it. The importer never holds
  the store across a network call.
- Logs go to the `timtapper::tcg_import` target: TCG+ ids, counts, seconds and error kinds. Never names, member numbers
  or tokens.
- Not persisted: the run's done and skipped counts (they restart with the next batch). A refresh while a run is
  going needs a second `Importer` on a clone of the client, since the run owns its client.

**How the screens call it** (`crates/ui/tcg_plus`, `timtapper-ui-tcg-plus`, and the app's `src/tcg_plus/`). The UI crate
holds the screens and depends on no client: it asks the app through `TcgPlusPort` (the trait in `port.rs`), which the
app provides as an `Rc<dyn TcgPlusPort>` context from `Ready` on native targets only. Without one (the web) the Settings
section, the "From TCG+" entry and route, and the live watch render nothing; `crates/ui/workspace/tests/routes.rs`
checks it.

- **The owner task** (`src/tcg_plus/owner.rs`, `owner_jobs.rs`): one `spawn_forever` task holds the client, the importer
  and the jobs. Every screen request is a `Command` with a `oneshot` answer, on one channel, so the importer's `&mut self`
  and its pacer are never shared. The loop serves the commands that have arrived, then does one unit of background
  work, and awaits the next command only when it has none: a single import, refresh, account or live check runs as soon
  as the owner has finished the unit it is on (one paced call, one listing page, or one run event). Two jobs are
  background: the **listing** (`ListingJob`, read one page per unit; every listing asked while it runs gets the same
  answer, and an "Import all" that asks for one queues from it) and the **run** (`Importer::run_step`, one queued event
  per unit). When both are going, they take turns. Cancel is a flag the run checks before each event. `Reconnect`
  (after a sign-in) drops the client and importer, which are built again from the saved token; `SignedOut` also clears
  the queue, the cached account and the listing's waiters.
- **Progress** is a `Signal<RunView>` created at the app's root (so it survives leaving the screen), written from the
  importer's `on_progress`; the titles of the last listing resolve the event being imported. The expiry flag
  (`Signal<bool>`) is set by a `SignedOut` answer and cleared by a success or a sign-in.
- **Queue** (`src/tcg_plus/queue.rs`): the ids in the settings (`tcg_plus_queue`). A value that isn't a list of numbers
  is logged and read as empty (the whole value is refused, not patched). The importer's `Queue` trait is implemented
  there; `encode_ids` writes it.
- **Vault** (`src/tcg_plus/vault.rs`): the importer's `TokenVault` over the session's `TokenVault::tcg_plus()`. A store
  that can't be read is logged by kind and reads as signed out.
- **Live check** (`src/tcg_plus/live.rs`): the owner refreshes the event (the importer's `refresh`), then reports, once
  each, the end (the stored placement, which is set only when the event is over) or the round paired since the last
  check (`pairing`, a round with its result in is not news). The last state told is kept per event in
  `tcg_plus_live:<event id>` (`r<round>` or `ended`). The follower (`crates/ui/tcg_plus/src/follow.rs`, `use_live_follower`,
  mounted once in the workspace root, so it runs on every screen) runs every check. Its decisions (what is read and
  when, what is posted) are `driver.rs` (`Follower::step` returns the wait; the clock, the port and the screen's side
  come in as values), tested in `driver/*_tests.rs` with a fake clock and port. Its pure timing is
  `schedule.rs` (`Schedule`, `next_wait`, `running_today`): the entered read every `ENTERED_EVERY` (15 minutes), each
  running stored event every `LIVE_EVERY` (3 minutes) until its end is told, with the wait set by the earliest due
  check (floor 5 s, ceiling `LIVE_EVERY`); signed out, it calls nothing and looks again every minute. The entered read
  is `Importer::entered_first_page` (tab 1, first page, through the owner's `Command::Entered`, rows as the list shows
  them); a today's event not stored is imported with `import_one` (an `ImportAnswer::Ask` is noted once per session).
  The event screen's `LiveWatch` only shows "Following live", read from the follower's `Following` signal. The notices
  are in-app (`Notifier`), and `tcg_plus_live_notices` turns them off (the checks go on, the notices don't).
- **Past events** (`stale.rs`, `catch_up.rs`): after the running events, each step of the follower reads at most one
  past event again, five seconds apart. Due are: one not read since its day ended, at once; one with no result yet,
  until noon of the next day (it may run past midnight); one last read a day ago and less than a week after its day; one
  whose stored standings have no names, read before this device first ran a version that does this
  (`tcg_plus_reading_since`), once; and one the person opens whose last read is a day old, first. An event just read
  rests for 25 minutes and one TCG+ refuses for a day; a refusal every call would meet (`ImportReason::stops_run`) puts
  the rest off for fifteen minutes. A refresh never creates: an event deleted while it is read stays deleted.
- **Carrying on** (`Owner::carry_on`, `retry.rs`): `tcg_plus_run_going` is set while an Import all is under way, and
  kept when it stops at a lost connection. Still set at a start, the list is read again and the run goes on. While the
  app runs, a lost connection is tried again every minute for a quarter of an hour, then every five. A cancel, a block
  or an expired sign-in clears the mark: those wait for the person.
- **Out of sight** (`keep_running.rs`, `hold.rs`, `crates/platform/notify/src/work.rs`,
  `packaging/android/{KeepRunning,AwakeWebView}.kt`): some seconds after other apps take its place, Android freezes a process that
  still waits in Recents (`isFrozen=true` in `dumpsys activity processes`), so everything stopped until the app was
  opened again. While an import runs, or an event is followed that starts within the hour or has started, a `dataSync`
  foreground service holds the process, with a partial wake lock. It starts while the app is on screen (Android refuses
  it later; `onResume` starts one that was refused) and is told each new progress line. The page has to stay alive too:
  Chromium freezes one that is out of sight for five minutes, and Dioxus runs no task while the page owes it the answer
  to an update, so on a Redmi with Android 11 the live checks at 3 minutes ran and the ones at 6 never did.
  `packaging/android/AwakeWebView.kt`, which `activity.py` puts under wry's web view, says the page is on screen for as
  long as there is work. Whether a notice also goes to
  the system is asked of the activity (`isOnScreen`), never of the page: on a Redmi with Android 11 the follower stopped
  at that question with the screen off. Google Play's listing has to declare the service's type (Policy › App content)
  before a bundle with it is uploaded. `tests/rendered_rust/test_rs_out_of_sight.py` opens other apps in the middle of
  an import and turns the screen off during an event, and reads only the fake's calls and the system's lists. A
  developer tools session has to let go of the app first (`detach`).
  Opening the app with a bare `am start -n …/dev.dioxus.main.MainActivity` during a run restarts its process, and every
  later test fails on a closed page: another session did that on the shared emulator on 2026-12-27.
- **Sign-in** (`AppTcgPlus::sign_in`): the session's `sign_in` with the window's title and `SignInError::text` for the
  failure; the token is kept in the vault, then `Reconnect`, then the account is read and cached (`tcg_plus_name`,
  `tcg_plus_member`) so it shows offline.
- **Web and tests**: nothing under `src/tcg_plus/` compiles for wasm. The UI crate's tests (`tests/tcg_plus`) render the
  section and the screen with a scripted port (`fake.rs`) in each state the port can be in; the click paths (the
  sign-in button, Import, Cancel, Resume) are not reachable from dioxus-ssr and are for the rendered suite.
- Not built: a proxy setting for TCG+.

**Driven builds never reach TCG+.** The owner's wiring (`src/tcg_plus/setup.rs`) is the build's: a release calls
`API_BASE` with the platform's secret store; a `test-driver` build calls the address in its data folder's
`tcg_plus_driven.txt` (`base=http://127.0.0.1:<port>`, a local fake; closed port 1 when the file is absent), with no
pause, and keeps its sign-in in `tcg_plus_vault.txt` (plain text, that file only). Its Sign in saves the fake token
`driven-sign-in-token` without opening a window. The client accepts `http://127.0.0.1` only in that build
(`BasePolicy::Loopback`, `timtapper-tcg-plus` feature `test-driver`), exact host, and `https://` only in a release:
`net.rs`'s unit tests check both policies. The owner's wiring is read at each client build, so a test may change the
address and sign in again.

**Fake TCG+ (tests).** `tests/rendered_rust/fake_tcg_plus.py` (the server; the answers are `fake_tcg_plus_answers.py`, the fixtures' routes) serves the client crate's anonymised fixtures (fake
names, fixed past dates, the rules flags beside `event` as the live answer sends them). It refuses a call without a
`Mozilla/5.0` User-Agent (403 page) or a wrong token (401), can block a path once with TCG+'s firewall page, and records
`problems` (a refusal, an unknown path); a rendered test fails on any problem. The owner's Rust test
(`src/tcg_plus/owner_tests.rs`) uses the importer's own fake server (`crates/platform/tcg_importer/tests/importer/server.rs`,
included by path) for the list, an import, a block stopped and resumed, and a renewal after a 401. Run them with
`cargo test -p timtapper tcg_plus` and `uv run pytest tests/rendered_rust/test_rs_tcg_plus.py -m rust_windows`
(after `build_driven.py windows`). The rendered flows run on the Windows build and on Android (`rust_android`, the same
cases through the target's `write_data_file`, which copies `tcg_plus_driven.txt` in with `run-as`, and `reach_fake`,
which is `adb reverse`); the web build has no TCG+ (the test checks it is absent). Each TCG+ flow restarts the app first
(an import run and its queue live in memory, so one test's would show in the next); the fake's field has 14
players (the standings table folds past ten). The fake serves a live round with `set_pairing` (the live check reads
it), holds the final results back with `hold` while an event runs (TCG+'s "not played" answer) and `release`s them
when it is over. `test_rs_tcg_plus_live.py`'s live tests (`test_live_notices_in_the_app_always_and_by_the_system_only_out_of_front`)
check the in-app notice, that an in-front app posts no system notice, that a round paired out of front posts exactly one,
and the end. Opening an event screen brings the live check forward to five seconds after the last one
(`Schedule::hurry`; the first is at once), not to the end of its three minutes, so a test reopens
the event. The Android tests check the notification permission (asked when the first running event is followed; refused
and allowed through the system dialog, then Settings' line), and a live notice reaching the system's notification list
(`dumpsys notification --noredact`, with `notice_real`).
The Windows app's own loopback is reached directly (`NO_PROXY`): the closed proxy catches only other addresses.

**Tests**: `crates/model/tcg_import/tests` (mapping, titles, games, standings, no I/O); `crates/platform/tcg_importer/tests`
(a fake TCG+ server with scripted replies: the listing and its paging, imports, merges, the block, the renewal, a
replaced client, cancel, skips, a refused queue, the optional parts, Bo3 results, reasons, a real in-memory store and
the app's store); `crates/platform/storage/tests/imports` (hand-added rounds, round gaps). No test calls the network.

**Checked live on 2026-12-21** (two real past events imported into a throwaway store: a 23-player best-of-one
Store Treasure Cup and a 1280-player Regional the player didn't make the cut of): the date (the first 10 characters of
`start_datetime`, already the local day in Europe), the event type from the series title, the player count, the
placement, every round with its table and result, the standings with tiebreakers (OMW / OOMW as TCG+ shows them), and
the recipe's leader (`extra_deck`, `type` "Leader", a catalogue code such as `ST10-002`). The same run found two client
bugs, fixed: calls without a browser-style User-Agent are refused by TCG+'s firewall, and the rules flags
(`is_best_of_one`, `only_swiss` …) sit beside `event`, not inside it. At the Regional, standings' `round_no` (10) was
the Swiss rounds played, with neither flag set (the event had a top cut).

**The kept list** (item 35, `src/tcg_plus/kept.rs`, `owner_kept.rs`; table `tcg_plus_listing` and `tcg_plus_listing_tab`,
revision 0009): the From TCG+ list shows the last list kept on this device at once (no call), then the first page of
each tab (`selected_tab` 1 entered, 3 past, `limit` 50) is read behind it and merged: the fresh page first, then kept
events the page doesn't list, unless TCG+ has no more (then the page is the whole tab). "Load older events" (also when
the person scrolls within a screen of the end, an `IntersectionObserver`) reads one more past page at the kept count
as the offset. Paging goes by the events received, not the page size (`list.rs`, `after`): a short page can't skip
events. A kept tab is replaced whole in one transaction, so a refused page leaves it as it was. Its rows are TCG+'s
answers, not the person's data: the backup never carries them, and sign-out clears both tables. Import all still reads
every page first (`ListingJob`), and its progress line says "Reading your event list… (page N)".

**Checked live on 2026-12-22, paging** (the user's account, read-only, two paced GETs of `my/event` with
`selected_tab=3&game_title_id=4&past_event_display_flg=1`): `total` 355; offset 0 gave 50 events and offset 50 gave 50
more, none in both (a page is as large as asked here). A short page wasn't seen, so the events-received rule is kept on
purpose.

**Checked live on 2026-12-22** (one standings read of a 23-player event, shape only): a one-player row has an empty
`display_name` (a team's row carries its name there), and the player sits under `users[0]` (`player_name`,
`membership_number`). The import read that empty text as the name, so imported standings had no names. The name is now
the row's team name when it isn't blank, else the player's, else `#` and the member number, else none (a hidden row, which
the table shows as "Hidden player"). Events imported before the fix get their names by themselves: the follower reads each once more (`stale.rs`).

**Checked live on 2026-12-24** (two events stored on the user's phone, a 2-player and a 14-player store tournament, read
off the app's screens and compared with TCG+'s answers): every round (table, opponent, result), the placement, the
player count and the standings rows shown (record, points, OMW, OOMW) are the same. Once an event is over, `pairing/{event}`
answers 400 `match_not_found` (`ECPairing001`), which the client reads as `NotPlayed`. The standings of 13 of the user's
bigger past events (store championships and treasure cups, 10 to 771 players) all say `only_swiss`, so none could show
a top cut. Neither stored event is known to have been followed while it ran.

**Still unverified** (a running event, or a top cut the player plays, checks them): `event_result` on a running event,
the live pairing, whether the standings change after every round, a top cut's rounds in `history`.

### Entering and withdrawing (item 56)

The only writes on the player's account (`crates/platform/tcg_plus/src/entry.rs`, the answers in `answers/`, the
words in `crates/model/tcg_import/src/entry.rs`):

| Call | Body | Answer |
|---|---|---|
| `GET event/{event}/before_application_questionnaire` (read as `Verb::Look`: a 404 that names no field means no questions) | none | `items[]` (`id`, `type`: 2 checkbox, 3 text area, 4 radio, 5 number, 6 pulldown; `title`, `answer_list`, `required`, `order`, `sub_questions`), `questionnaire_summary` |
| `GET /masterdata` (public, read before each entry) | none | `master.app_version[0].value`, sent as `app_version` |
| `POST event/apply/{event}` | `{"questionnaire_items": [{"id", "answer", "title"}…], "pref_code_for_add_points": null, "app_version"}`; items sorted by id, several values joined by `,` | `team_status` `alternate winning` is the waiting list; `not_registered_address: true` means the address is added on TCG+'s page. A refusal is `{"error": {"validations": {field: ["CODE\|{json}"]}}}`: codes and fields (`Declined`), words by code |
| `DELETE {id}/register` | `{"cancel_reason": 4}` | `id` is the entry's own `id` when the entered list gives one that differs from the event's, then the event's id (`withdraw_targets`); a 404 that names no field means no route for that id, so the next one is tried; none left means the TCG+ page |

Rules:

- Every write is sent once (`TcgPlus::write`, through the pacer). Nothing retries it, nothing renews the sign-in and sends
  it again, and a 500, a block or a refusal is shown as it is. After an entry or a withdrawal the Upcoming tab reads the
  entered list again.
- A withdrawal reads the entered list first (tab 1, one page of 100); if that read fails, no DELETE is sent.
- The entered list's `event_id` tells an entry's own id from the event's; an id that is another entry's is never used.
- The TCG+ page for a withdrawal the app can't make (or a question it can't answer) is a link in the panel, opened in
  the system browser. The sign-in window's `visit(url)` is not built.
- The body follows the site's own calls (`pref_code_for_add_points`, `app_version`, and `cancel_reason` for the
  DELETE); the brief named only `questionnaire_items`, so the other fields are a departure, kept on purpose.
- Tests: `crates/platform/tcg_plus/tests/tcg_plus/{entry,withdraw}.rs` against the local server (the body, each outcome,
  one send after a 500, a 403 block or a refusal, the withdrawal order); `answers` and `model/tcg_import` unit tests;
  the owner and rendered tests in `tests/rendered_rust/` (the fake answers the POST and DELETE, never TCG+).
- No test sends a write to the user's account.

**Real entry: not yet done.** The user tries one real entry through the app; the date and the result go here when it is
done. Until then the real-entry check of item 56 stays open.

## Leader catalogue and portraits

Before a release, refresh the bundled catalogue and portraits so fresh installs start current:

```sh
cargo run -p timtapper-leaders -- --proxy socks5h://127.0.0.1:9050          # only missing portraits
cargo run -p timtapper-leaders -- --proxy socks5h://127.0.0.1:9050 --force  # re-crop every portrait
```

The stand-in, "Other leader" (`timtapper_catalog::stand_in`, code `OTHER-0`), isn't in `leaders.json`: the app adds it to
the bundled list (`catalog::bundled`), so every install gets it with the list. Its name is translated where the shared
catalogue is read (`crates/ui/shared/src/leaders.rs`) and on share cards; its picture is drawn by hand
(`assets/leaders/OTHER-0.webp` in the app crate).

optcgapi.com can lag a release by days (ST37 and ST38, out on 2026-12-18, weren't there two days later). Check the newest
sets on Bandai's English card list (through the proxy too), and write a leader it lacks by hand into
`crates/tools/leaders/data/official_leaders.json`: the next build bundles it with its picture from that site, and
installed apps (2.4.0 on) read the list and the finished portrait from GitHub's `main` branch
(`timtapper_catalog::official`), in the daily check and in "Update leaders". So a new leader needs no release: build the
portrait, commit it with the list, push to `main`. Never move or rename either file: every install asks for those
addresses. Once the API lists a leader its record wins, and the log says to take the entry out. Don't add its set id to `sources`: installed
apps then still sync the set when the API gets it.

**The daily job adds those leaders by itself.** `timtapper-leaders official` (`crates/tools/leaders/src/official_job.rs`)
reads Bandai's card list: the set menu on its newest page, then the pages of the newest two boosters and the newest two
starter decks (one page at a time, two seconds apart). `bandai.rs` reads a set's leaders by the page's card blocks (the line
that says LEADER, the name, the colour); parallel pictures are skipped, a page with no card or a cut-off card is an
error, and a page with cards and no leader is an empty result. `official_update.rs` then writes the leaders the card API
lacks into `official_leaders.json` (taking out the ones it lists now), makes their portraits with the default crop,
and writes the portraits before the list. `--dry-run` shows the plan and writes nothing.
`.github/workflows/official-leaders.yml` runs it every day at 05:17 UTC on GitHub's runners (`--direct`, which the tool
refuses anywhere but a GitHub runner: a developer's machine always goes through the proxy). Its `packaging/official_pr.sh`
opens a pull request on a branch of the day with every new portrait shown, so a person checks the faces
(`portrait_crops.json`) before merging. The repository must allow Actions to open pull requests (Settings › Actions ›
General › Workflow permissions), or the job's last step fails. Checked on 2026-12-22: a dry run through Tor read Bandai's
menu and the newest sets' pages without a parse error. The card API (`optcgapi.com`) refused the Tor route from this
machine ("cannot complete SOCKS5 connection"), so the comparison with the API runs live only on GitHub's runners, which
fetch directly. Fixtures are in `crates/tools/leaders/tests/golden/bandai`,
saved from the live pages (the "no leader" page is the OP-18 page with its leader blocks taken out). The workflow has
run on GitHub since 2026-12-23, on schedule since 2026-12-24: both runs read every page and found no leader to add, so
the pull request step hasn't had one to open yet.

It fetches only through a `socks5h://` proxy (Tor's, for one; `TIMTAPPER_PROXY` instead of `--proxy`), never from
this machine's own address, and refuses to run without one: `socks5h` also leaves the name lookups to the proxy.
`crates/platform/catalog_fetch/tests/fetch/proxy.rs` proves it with a stub SOCKS5 proxy: every request reaches it with
the host's name (a `.test` name that never resolves here), never an address, and with the proxy down the fetch fails
as a network error while the site, up on this machine, is never reached. It
writes `assets/data/leaders.json` (laid out byte for byte as the Python builder did) and
`crates/app/timtapper/assets/leaders/<code>.webp` (inside the app crate, the only place `asset!` bundles from; the list
is written last, and only when every portrait it lists is there, so a failed portrait leaves the list as it was and a
rerun fetches only the missing ones)
(quality 82, as before), cropping each card at its face in `crates/tools/leaders/data/portrait_crops.json` and
lifting the "SAMPLE" watermark placed in `portrait_overlays.json` (`watermark.png` is the word's mask). A card with
no placed face gets the default crop and a warning: add it to `portrait_crops.json` and run with `--force`.

**Face positions.** Each portrait is cropped around the face position set for that card in
`crates/tools/leaders/data/portrait_crops.json`: `{"OP01-001": [cx, cy, side]}`, as fractions of the card width.
Automatic face detection found only 6 of the first 138 faces in One Piece card art, so positions are set by eye. A card with
two characters (e.g. ST22-001 Ace & Newgate) takes a list of boxes, and each face fills one vertical strip. A new
leader without an entry gets the default upper-middle crop and a warning: add an entry and rerun with `--force`.

**Watermarks.** Where the card image's "SAMPLE" watermark crosses a face, `data/portrait_overlays.json` locates it
and it's lifted before cropping, as letter boxes or as the whole word, drawn with the letter shapes in
`data/watermark.png`. On most cards it's see-through and the art under it is recovered exactly; on a few it's solid
white, and `"opaque": true` paints the letters over from the surrounding art instead
(`crates/tools/leaders/tests/overlay.rs` pins both).
