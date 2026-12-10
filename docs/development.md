<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/13 16:19:34.144622
+ Revised: 	2026/12/10 12:00:00.180397
-->

# Development guide

[README](../README.md) · [User guide](user-guide.md) · **Development guide** · [Contributing](../CONTRIBUTING.md) · [Changelog](../CHANGELOG.md)

Building, testing and releasing Timtapper on every platform. New here? Get the code, then read
[The Rust rewrite](#the-rust-rewrite-branch-rust-rewrite) (the app being built) and [Tests](#tests);
[CONTRIBUTING.md](../CONTRIBUTING.md) says how to send a change.

[Get the code](#get-the-code) · [Rust rewrite](#the-rust-rewrite-branch-rust-rewrite) ·
[Releases](#releases-rust) · [Rendered tests](#rendered-tests-rust) · [Tests](#tests) · [Backlog](#backlog) ·
[Project layout](#project-layout)

## Get the code

| Forge    | HTTPS                                        | SSH                                    |
|----------|----------------------------------------------|----------------------------------------|
| GitHub   | `https://github.com/Ran-n/timtapper.git`     | `git@github.com:Ran-n/timtapper.git`   |
| GitLab   | `https://gitlab.com/Ran-n/timtapper.git`     | `git@gitlab.com:Ran-n/timtapper.git`   |
| Codeberg | `https://codeberg.org/ran-n/timtapper.git`   | `git@codeberg.org:ran-n/timtapper.git` |

The Rust app lives on the `rust-rewrite` branch until it ships (`git switch rust-rewrite`).

## Backlog

Planned work lives in [TODO.md](../TODO.md), one self-contained item each, in priority order (first = next).

## Stack

| Layer   | Technology                                                            |
|---------|-----------------------------------------------------------------------|
| UI      | Flet 1.0 (Android APK, desktop, web on Pyodide)                       |
| Storage | SQLite via SQLAlchemy 2.0, schema migrated by Alembic on startup      |
| Images  | Pillow, with the Poppins font bundled (OFL)                           |
| Leaders | Bundled JSON + optcgapi.com, release dates from Limitless TCG (httpx) |
| Tooling | uv, ruff, pytest (+ hypothesis, respx)                                |

## Requirements

- Python ≥ 3.14
- [uv](https://docs.astral.sh/uv/)
- For Android builds: the Flutter/Android toolchain that `flet build` uses
- For Windows builds: Visual Studio's C++ desktop workload (what `flet build windows` needs) and
  [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`winget install JRSoftware.InnoSetup`) for the installer

## The Rust rewrite (branch `rust-rewrite`)

The app is being rewritten in Rust + Dioxus 0.7 for speed (numbers below). Until it reaches parity it lives on this
branch next to the Python tree, which stays the shipped app.

| Layer   | Technology                                                                         |
|---------|------------------------------------------------------------------------------------|
| UI      | Dioxus 0.7.10 (WebView2 on Windows, the system WebView on Android, wasm on the web) |
| Storage | SQLite via rusqlite (bundled); on the web SQLite in wasm, file bytes in IndexedDB  |
| Images  | tiny-skia + ab_glyph, with the Poppins font bundled (OFL)                          |
| Tooling | cargo, clippy, rustfmt, dx (dioxus-cli)                                            |

Ported so far, each crate with the Python tests of what it replaces:

| Crate                     | Replaces                                                                    |
|---------------------------|-----------------------------------------------------------------------------|
| `crates/model/events`     | `events/domain.py`, `events/naming.py`, the rules of `events/repository.py` |
| `crates/model/stats`      | `stats/compute.py` (leaders keyed by card code, not database id)            |
| `crates/model/catalog`    | `core/card_colors.py`; the rules of `catalog/repository.py` and `catalog/sync.py`; parsing of `catalog/optcgapi.py` and `catalog/limitless.py`; cropping of `catalog/portraits.py` |
| `crates/platform/catalog_fetch` | the downloads of `catalog/*.py`, `ui/leader_updates.py`'s daily check, the downloaded-portrait folder |
| `crates/platform/prefs`   | Flet's `SharedPreferences` (a JSON file; local storage on the web)          |
| `crates/tools/leaders`    | `scripts/build_leaders.py`, fetching only through a `socks5h://` proxy      |
| `crates/model/backup`     | `backup/json_backup.py` (export byte for byte as Python's)                  |
| `crates/model/i18n`       | `i18n/__init__.py` and `i18n/translations.py` (Spanish and Galician tables) |
| `crates/model/share`      | the event, matchups and summary cards of `share/render.py`                  |
| `crates/platform/storage` | `events/repository.py`, `catalog/repository.py`'s tables, restoring backups, the web's IndexedDB copy; `SharedStore`, the one database every screen shares |
| `crates/platform/clock`   | the clock: now (backup stamps, the leader check) and today's local date, the browser's on the web |
| `crates/ui/shared`        | `ui/theme.py`, `ui/widgets.py`, the notifier and confirm dialog; `Services`, what the app wires and screens use; the translated sentence of every store error |
| `crates/ui/workspace`     | `ui/app.py`: the routes, the top and navigation bars, the theme on the page |
| `crates/ui/settings`      | `ui/settings_view.py` (language, theme and mode, leader update, backup) |
| `crates/ui/events`        | `ui/events_view.py`, `ui/filters.py` (the Events tab: search, filters, new event) |
| `crates/ui/event`         | `ui/event_view.py`, `ui/leader_picker.py`'s use (the event screen: header, rounds, games, share) |
| `crates/ui/stats`         | `ui/stats_view.py` (the Stats tab and its two share cards) |
| `crates/ui/event`         | `ui/event_view.py` (the event screen, edited in place); the leader picker (`ui/leader_picker.py`) is in `crates/ui/shared` |

Requirements:

- The Rust toolchain `rust-toolchain.toml` pins (1.95.0, with the wasm and Android targets); rustup installs it.
- `dx` at the same version as the `dioxus` crate: `cargo install dioxus-cli --version 0.7.10 --locked`.
- Web builds compile SQLite's C code for wasm: point `CC_wasm32_unknown_unknown` and `AR_wasm32_unknown_unknown`
  at a clang that has the WebAssembly target, e.g. the NDK's `toolchains/llvm/prebuilt/windows-x86_64/bin/clang.exe`
  and `llvm-ar.exe`.
- Android builds: `ANDROID_HOME` (the SDK), `NDK_HOME` (an NDK, 28.2 tested) and `JAVA_HOME` (JDK 21), and Python
  for `packaging/android/ndk_link.py`. dx 0.7.10 on Windows hands the NDK clang its argument file with backslashes
  that clang drops, so `.cargo/config.toml` routes Android links through that wrapper; on another host set
  `CARGO_TARGET_<TRIPLE>_LINKER` to the NDK clang instead.

Build (from `crates/app/timtapper`):

```sh
dx build --release --platform desktop                                     # target/dx/timtapper/release/windows/app
dx build --release --platform web                                         # target/dx/timtapper/release/web/public
dx build --release --platform android --target x86_64-linux-android       # an emulator; aarch64-linux-android for phones
```

dx 0.7.10 builds one Android ABI at a time, writes `versionCode = 1` and signs nothing, so Android would refuse
its APK as an update of the Python app. The Android release is one command from the repository root instead:

```sh
python packaging/android/build.py 1.6.0      # default: the workspace version
```

It writes `dist/timtapper-<version>-<abi>.apk` for arm64-v8a, armeabi-v7a and x86_64,
`dist/timtapper-<version>-universal.apk` (all three) and `dist/timtapper-<version>.aab`, each with a `.b3`
checksum (`b3sum --check` reads it). Each gets the Python build's version code
(`(major*10000 + minor*100 + patch)*10000`, plus 1000/2000/4000 for armeabi-v7a/arm64-v8a/x86_64, nothing for the
universal APK and the AAB) and is signed with the upload key (`../secrets/timtapper-upload.jks`, alias `upload`;
`TIMTAPPER_KEYSTORE`, `TIMTAPPER_KEY_ALIAS` and `TIMTAPPER_KEY_PASSWORD` override): APKs with apksigner, the AAB
with jarsigner. The version must be above the installed Python release's.

armeabi-v7a builds only through a patched copy of Dioxus's `manganis` (`vendor/manganis`, wired by
`[patch.crates-io]` in `Cargo.toml`): 0.7.10 refuses every 32-bit Android target in a callback nothing here uses.
`vendor/manganis/PATCHED.md` says what changed and what to do on a Dioxus upgrade; `vendor/` stays out of the
workspace, so its code is built as published and not linted.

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

- The database is the Python app's file at Alembic revision 0006, opened in place. A fresh install creates exactly
  that schema (`crates/platform/storage/src/schema.sql`), so either app opens it.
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
  JSON-encoded. The first start of the Rust app with none of its own `lang`, `theme` and `theme_mode` reads them and
  saves each value it knows under its own key (`timtapper_prefs::legacy`, called from `settings.rs`); an unknown value
  is logged and skipped, a missing or unreadable store is logged at info. It then sets `python_settings_checked`, so
  later starts never look again. The formats are recorded in `legacy.rs` and in `crates/platform/prefs/tests/fixtures/`
  (the Windows one copied from a real Python install; the Android and web ones from the plugin's source,
  `LegacySharedPreferencesPlugin.kt` and `shared_preferences_web.dart`). The Windows carry-over is tested in the real
  app by `packaging/tests/test_settings_carry_over.py` (marker `rust_windows`).
- Leaders: the bundled `assets/data/leaders.json` is installed on every start (new leaders arrive with an app
  update); once a day, after the events load, a background check asks optcgapi.com for the set ids and updates the
  catalogue when one is new (`crates/app/timtapper/src/catalog.rs`). Its state is `leaders_checked` and
  `leader_sources` in `settings.json` in the data folder (local storage on the web); the Python app's values in
  Flet's preferences aren't carried over, so the first Rust start checks once. Downloaded portraits go to
  `<data folder>/leaders/<code>.webp` (as the Python app kept them; lossless WebP), on the web to local storage.
- Backups: every format the Python app wrote (versions 1 to 3) restores, and an export is byte for byte what the
  Python app writes (`tests/writes/export.rs` against a Python-made export).
- The schema stays at 0006 until the switch, so the Python app can still open a database the Rust app wrote.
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
  empty framed tile. `tests/cards/` pins each card against its own reviewed image in `tests/golden/` (the Python
  suite's tolerance: at most 400 pixels off by more than 48) and against the Python goldens copied into
  `tests/fixtures/python/` at layout level (downscaled tenfold, under 3% of pixels off by more than 40), since two
  rasterisers never agree pixel for pixel. After an intended change, run
  `TIMTAPPER_UPDATE_BASELINES=1 cargo test -p timtapper-share --test cards`, look at every rewritten image, and keep
  it. The drawing crates are optimised even in debug builds (`[profile.dev.package.*]` in `Cargo.toml`), so the
  tests take seconds.
- Web: the database lives in memory; after every write `Services::write` (or `Services::changed`) calls
  `SharedStore::keep`, which saves the bytes to IndexedDB, and shows the person an error when that fails (the change
  is then only in memory).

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
`--error-soft`, `--success`, `--success-soft`, `--on-accent`), which the shell writes from `Scheme::css_vars` for the
mode, so a theme or mode change restyles without redrawing; System mode leaves the choice to `prefers-color-scheme`, and
the page root carries `mode-<mode>` for styles that preview other palettes. Each screen crate keeps its own stylesheet
(`crates/ui/<screen>/assets/<screen>.css`, exported as `<SCREEN>_CSS`), and the shell loads them all from the start, so
a tab opened for the first time is never drawn unstyled; a new screen's stylesheet joins that list in
`crates/ui/workspace/src/lib.rs`. The fonts and pictures a screen shows are bundled with `crates/ui/shared/assets/`
(copies of the root `assets/`, which the share cards use; a test fails when they differ). UI tests render components to
HTML with dioxus-ssr inside `timtapper_ui_shared::test_support::Harness` (feature `test-support`): a real SQLite
database in memory, settings in a map, and stand-ins for the network and the cards.

Tests: `cargo test --workspace`. The browser tests (`tests/browser.rs` in `timtapper-storage`, `timtapper-prefs` and
`timtapper-catalog-fetch`) run in headless
Chrome: install `wasm-bindgen-cli` at the `wasm-bindgen` version in `Cargo.lock` (0.2.130:
`cargo install wasm-bindgen-cli --version 0.2.130 --locked`), unzip the chromedriver for your Chrome's version from
Chrome for Testing (`https://storage.googleapis.com/chrome-for-testing-public/<version>/win64/chromedriver-win64.zip`)
into `target/tools/`, then, with the wasm `CC`/`AR` variables above:

```sh
CHROMEDRIVER=target/tools/chromedriver-win64/chromedriver.exe \
  cargo test --target wasm32-unknown-unknown -p timtapper-storage -p timtapper-prefs -p timtapper-catalog-fetch --test browser
```

Lint every target, since Android and web code doesn't compile on the host (the
web one needs the `CC_wasm32_…` variables above, the Android one `CC_x86_64_linux_android` and
`AR_x86_64_linux_android` pointing at the NDK's `x86_64-linux-android28-clang.cmd` and `llvm-ar.exe`):

```sh
cargo clippy --workspace --all-targets --features timtapper/desktop -- -D warnings
cargo clippy -p timtapper --all-targets --features timtapper/desktop,timtapper/test-driver -- -D warnings  # the driver
cargo clippy --workspace --exclude timtapper-leaders --exclude timtapper-sign --target x86_64-linux-android --features timtapper/mobile -- -D warnings
cargo clippy --workspace --exclude timtapper-leaders --exclude timtapper-sign --target wasm32-unknown-unknown --features timtapper/web -- -D warnings
# the model crates' property tests (proptest) run natively only, so their wasm lint leaves the tests out
cargo clippy --target wasm32-unknown-unknown -p timtapper-stats -p timtapper-backup -p timtapper-events   -p timtapper-catalog -p timtapper-catalog-fetch -- -D warnings
```

### Logging (Rust)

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
  share sheet logs the file's type and size, not its name). They do carry folder paths, so the Windows account name.

`packaging/tests/test_data_folder_move.py` checks it in the real app: `LOG_LEVEL=debug` shows DEBUG lines, the move is
logged on standard output and in the file. It points `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY` at a closed local
port as an `http://` proxy, so the start-up leader check fetches nothing (reqwest honours them; ureq, the updater's
client, would ignore a `socks5h://` one, as it lacks its `socks-proxy` feature, and connect directly).

### About and licences (Rust)

Settings › About (`crates/ui/settings/src/about.rs`) follows the global About standard: the app's mark, name and line,
`Version X · <platform> release` or `Built from source` (`AppFacts`, provided by the app from the updater's
`release_target`, or `TIMTAPPER_RELEASE_TARGET` compiled in on the web), the author, Breren's logo linking
breren.com, the licence and the third-party ones, and links to the source, the releases, the changelog and
CONTRIBUTING's "Reporting Bugs". External links open in the system browser (Dioxus's navigation handler on Windows
and Android, `target=_blank` on the web).

- **Logo:** `assets/breren-logo.svg` is the company's file unchanged (the About test compares it when the `breren`
  site repository sits beside this one); `breren-logo-light.svg` and `-dark.svg` keep its shapes with one palette
  each, since an SVG picks its colours by the system's scheme and the app's theme can differ. The stylesheet shows the
  one for the brightness on screen (the root's `mode-*` class, and in System mode the platform's scheme or Android's
  `data-system`).
- **Licence texts** are assets in `crates/ui/settings/assets/licences/`, fetched when their section first opens, so
  none weighs on the start (the PayBack License alone is 125 KB): copies of `LICENSE`, Poppins' OFL, the Material
  Icons' CC BY 4.0 and the bye jester's Fluent Emoji MIT notice, and `rust-crates.html`, every shipped crate's
  licence by `cargo about` (settings and template in `packaging/licences/`: the release targets, no build or dev
  dependencies, our own unpublished crates left out; every licence met on 2026-12-07 is permissive or MPL-2.0).
  `packaging/tests/test_licences.py` fails while a copy differs from its source. After `cargo update`, a new
  dependency or a changed licence file:

```sh
cargo install cargo-about --locked --features cli   # once
python packaging/licences.py
```

### Quitting (Rust)

Closing the window (its button, Alt+F4) and the Windows session ending both end tao's event loop; its last event
(`LoopDestroyed`, seen through `with_custom_event_handler` in `launch.rs`) runs `shutdown::run`, and so does restarting
into an update. Background work on its own thread registers with `timtapper_lifecycle` (today the update's download and
install, `updates/work.rs`) with the flag it watches; quitting raises every flag and waits up to 1.5 s for the work to
end (a cancelled download removes its partial file; an exe swap finishes), then logs `stopped`, or `stopped, with work
still running` naming what was cut off. The process is gone within 2 s.

What needs nothing: the database and settings are written on the UI thread, so a write ends before the close is even
handled, and each write is atomic (SQLite's transaction; settings and portraits go to a temporary file, then a
rename). The leader check is a future on the UI's runtime that ends with it, and the update timers only sleep.

On Android the app never finishes its activity (the back button moves it to the background), so it is destroyed
only when the app is swiped away in Recents or Android destroys it: `MainActivity.onDestroy` calls the app's
`stopBackgroundWork` (JNI, `shutdown.rs`) before tao tears the activity down, then ends the process (below). The web
has nothing
to stop: the database is saved after each write, and the page's fetches end with it.

`packaging/tests/test_shutdown.py` (marker `rust_windows`) runs the plain app (`packaging/tests/plain_app.py`) with the
leader check's download held open by a local proxy that never answers, then closes the window (posted `WM_CLOSE`: the
process is gone within 2 s, the log ends with `stopped`) or ends the session (`WM_QUERYENDSESSION` and `WM_ENDSESSION`
sent to each of its windows, as Windows does: `stopped` within 2 s).
`tests/rendered_rust/test_rs_android_system.py::test_removing_the_app_from_recents_stops_its_work_first` removes the
app's task as Recents does (`cmd activity stack remove`) and finds `stopped` in its log file.
`crates/app/timtapper/tests/cli.rs` runs `timtapper --version`.

### Coverage and mutants (Rust)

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

### Releases (Rust)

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
python packaging/windows/test-installer.py --over ../timtapper/dist/timtapper-1.5.0-windows-x64-setup.exe  # from Python
python packaging/android/build.py                      # dist/: three APKs, the universal APK, the AAB
python packaging/web/build.py                          # dist/: the site zip, .b3, .minisig (the site: target/web-site)
uv run pytest packaging/tests/test_web_release.py -m rust_web   # first visit, offline, a new release takes over
```

**The web release** (`packaging/web/build.py`): dx's web build with the size profile `web-release` (`opt-level =
"z"`) and no debug symbols, the asset paths Dioxus keeps in the wasm scrubbed (`release_env.scrub`) before anything is
compressed, brotli and gzip copies beside every file that compresses (GitLab Pages and Codeberg Pages serve them;
GitHub Pages compresses by itself), and a service worker (`packaging/web/sw.js`, registered by `register.js` once the
first screen is drawn) that keeps the build for repeat and offline visits. A new release's worker installs on a visit
and takes over on the next one, which reloads once. It sits where the Python site's did, with the same cache prefix and
"activate" message, and drops the Python app's own cache, so Python visitors move over like to any new build; the data
stays in IndexedDB on the same origin. The page preloads the wasm beside the script. At 18 Mbit/s a first visit is
ready in 0.91 s (median of five, 2026-12-06), against the Rust slice's 1.47 s. The wasm dx hands over is already
optimised: dx keeps its own Binaryen in `~/.dx/tools` (`binaryen-129`), a second `-Oz` pass (Binaryen 134) took only
4.8 KB off 3.61 MB and 3.3 KB off the 1.30 MB brotli copy (2026-12-08), and dx's `[web.wasm_opt] level = "z"` changed no
byte; so the build adds neither. The browser tests reach only their own server: Edge resolves no other host, since the
app's daily leader check would otherwise ask optcgapi.com and Limitless TCG from this machine.

Both build scripts give release builds `TIMTAPPER_RELEASE_TARGET` (so the app's updater knows which file is its own;
a build without it is a build from source and never offers updates) and `release_env`'s path remaps, refuse an
artifact that still names the builder, and `--unsigned` leaves the `.minisig` out for a local test build. The
installer (`packaging/windows/timtapper.iss`, Inno Setup 6) is per user, into `%LOCALAPPDATA%\Programs\Timtapper`,
with the Python installer's `AppId`, so it upgrades a Python install in place (an all-users one where it is).
`timtapper --version` prints `Timtapper X.Y.Z`.

**The updater** (`crates/platform/updater`, wired in `crates/app/timtapper/src/updates.rs`): GitHub and GitLab are
asked at once for the latest release; a newer one with this target's file, `.b3` and `.minisig` is offered; the
signature's trusted comment (`timtapper-release-v2 version:<v> file:<name> blake3:<hash>`) must hold for a built-in
key before a byte of the file is fetched, and the bytes must match both hashes after. Windows swaps the running exe
(an all-users install through an elevated copy of itself, `--replace-installed`) and restarts; Android hands the APK
to the package installer through the app's `FileProvider`. Debug builds read `TIMTAPPER_RELEASE_TARGET`,
`TIMTAPPER_UPDATE_SOURCES=<github-url>|<gitlab-url>`, `TIMTAPPER_UPDATE_KEY` and `TIMTAPPER_UPDATE_DIR`, so tests run
it against a local server (`crates/platform/updater/tests/support/server.rs`); release builds ignore them. An
Android app gets no environment, so its debug build also takes `TIMTAPPER_UPDATE_SOURCES` and `TIMTAPPER_UPDATE_KEY`
as they were at compile time. A handed-over APK isn't deleted at once: Android's installer reads it after the
hand-over returns (deleting it made every update fail with "There was a problem parsing the package"); a later
start's tidy-up removes it once it is 40 minutes old.

**The whole update, end to end** (opt-in; the first run builds for several minutes into `target/e2e`, apart from the
rendered suite's builds): a 0.0.1 build finds 0.0.2 on a local release server, downloads and checks it, and restarts
into it, as a portable copy and as an installed one whose installed-app record then says 0.0.2 (Windows), or through
Android's installer with the data kept (Android). The versions come from `TIMTAPPER_TEST_VERSION`, which only a debug
build reads at compile time (`target::VERSION`, used by `--version` too); the release is signed with a key made for
the run.

```sh
uv run pytest packaging/tests/test_self_update.py -m rust_windows                                          # Windows
TIMTAPPER_AVD=timtapper_rendered uv run pytest packaging/tests/test_self_update_android.py -m rust_android  # Android
```

**Keys.** The two public keys are built in (`RELEASE_KEYS` in `crates/platform/updater/src/signature.rs`, the signing
key first, then the backup) and printed in the README. The signing key lives GPG-encrypted in
`~/.release-keys/timtapper-release-signing.key.gpg` (decrypted only into the pipe), with a copy in the maintainer's
KeePass; the backup key lives only in KeePass. Neither goes to CI or a forge. Sign by hand with either pipe:

```sh
gpg --batch -q -d ~/.release-keys/timtapper-release-signing.key.gpg | cargo run -q --release -p timtapper-sign -- sign - dist/timtapper-<v>-*
keepassxc-cli show -s -a Password <db.kdbx> "timtapper release signing" | cargo run -q --release -p timtapper-sign -- sign - dist/timtapper-<v>-*
cargo run -q -p timtapper-sign -- verify dist/timtapper-<v>-*         # against the built-in keys
```

A lost or stolen signing key: sign the next release with the backup, and in it replace the built-in keys with the
backup and a new key. Losing both means everyone downloads the next version by hand. Known limits: no operating-system
code signing (the first download is checked only by hand), no rollback.

**Releasing.** Bump the version and write its `CHANGELOG.md` section, then push the tag `vX.Y.Z`. CI
(`.github/workflows/release.yml`, the `windows` and `release` jobs of `.gitlab-ci.yml`) refuses a tag that isn't the
workspace version or a version without a CHANGELOG section (`packaging/release_notes.py`), runs the tests, builds the
portable exe and the installer, runs the installer test, builds the web zip and runs its browser tests (GitHub only:
GitLab's runner has no NDK, so the maintainer adds the web zip there with the Android files), checks the `.b3` files with a pinned `b3sum`, attests the
build (GitHub) and drafts the release `Timtapper X.Y.Z` with that section as its text (GitLab has no drafts: its
release is dated a year ahead, so it isn't the latest until its date is set). The release key and the Android upload
key never go to CI, so the maintainer then, from the tag's checkout: downloads the drafted Windows files into `dist/`
and signs them with the pipe above; builds Android with `packaging/android/build.py` (checks, signs the APKs,
checksums, `.minisig`); uploads the `.minisig` files, the Android files and (GitLab) the web zip with its `.b3` to both
releases; publishes. Codeberg
mirrors the code only (no CI there: its runners stop at 10 minutes). Every push and merge request runs the lint and
tests (`.github/workflows/ci.yml`: all three targets; GitLab: the desktop one).

### Rendered tests (Rust)

`tests/rendered_rust/` drives the real app as rendered, the same cases on three targets: the Windows build in its
WebView2 window (marker `rust_windows`), the web build in headless Edge (`rust_web`) and the APK on an Android
emulator (`rust_android`). All three go through Playwright over the Chrome DevTools Protocol: WebView2's debugging
port, Edge's, and the Android WebView's developer-tools socket forwarded by adb (through `rs_cdp_relay.py`, which
answers the one browser-wide call the WebView refuses). Input is posted to the page, never the person's mouse or
keyboard; state comes from the app, never from pixels. None of them run by default.

The app's `test-driver` feature (never in a release) makes this possible:

- it refuses to start on real data: on Windows without a `TIMTAPPER_DATA_DIR`, on Android unless it is the separate
  `com.breren.timtapper.driven` package, on the web unless it is served from this machine;
- it never goes online (the leader check and "Update leaders" fail as offline ones do), and shares are recorded
  instead of opening a dialog;
- the Windows window is cloaked (painted, never on screen) unless `TIMTAPPER_SHOW_TEST_WINDOW=1`;
- `window.timtapperDriver({cmd})` answers commands (`appearance`, `reset` to the demo events, `clear`, `event`, `go`,
  `close`, `dialogs`, `shared`, `shared_file` for a recorded share's bytes, `real_share` to hand shares to the real
  platform sheet) and `#timtapper-state` holds the screen, its generation, the events, the language, theme, mode, the
  latest notice and a count of store writes, so a test can prove an unchanged field saved nothing
  (`crates/ui/workspace/src/driver/`).

```sh
python tests/rendered_rust/build_driven.py              # windows, web and android; or name the ones to build
uv run pytest tests/rendered_rust -m "rust_windows or rust_web or rust_android"
uv run pytest tests/rendered_rust -m desktop_real       # opt-in: real mouse and keyboard on a shown window
```

The Android target boots `TIMTAPPER_AVD` headless when no emulator runs. Use a fresh AVD: the old
`generic_phone_api34` one boots with its user stuck locked, where no app can start. Make one once with
`avdmanager create avd -n timtapper_rendered -k "system-images;android-34;google_apis;x86_64" -d pixel_7`, then
run with `TIMTAPPER_AVD=timtapper_rendered`.

A freshly booted emulator's launcher often stops answering, and its "Application Not Responding" dialog then takes
the back key and the touches meant for the app: every later Android test failed after it. `scripts/android_phone.py`
closes another app's error dialog before each key and touch (`Phone.clear_way`, logged as a warning); one of the app
under test's own fails the test.

The Windows baselines are drawn at 96 DPI: WebView2 lays the page out at its monitor's scale whatever the tests
emulate, so the driver moves its cloaked window to a monitor at 100 % when it starts on a scaled one, and logs an error
when there is none (`crates/app/timtapper/src/driver/window.rs`). The `timtapper_rendered` emulator's system bars
differ by 8 px from one boot to the next, and the page takes the space between them (2202 or 2210 px), so the Android
driver sizes the display until that space is the 1080 × 2210 px the baselines were drawn at (`APP_AREA` in
`tests/rendered_rust/rs_android.py`, through `Phone.size_app`; `Phone.close` puts the size back). The web's scrolled
screens moved by 1 px on 2026-12-08 (a scroll offset rounded differently; cause not found).

Every screen is compared with a reviewed baseline in `tests/rendered_rust/baselines/<target>/`, in light and dark, at
the narrowest window (360) and in the longest locales, and every text on it must read at 4.5:1 (icons 3:1). After an
intended visual change, rewrite them with `TIMTAPPER_UPDATE_BASELINES=1`, look at every changed picture, keep them;
`test_rs_checks.py` shows a broken baseline fails. Colours meet the contrast rule by construction:
`Scheme::inks` (`crates/ui/shared/src/legible.rs`) moves each palette's secondary text and accents toward its text
colour just far enough, and a unit test checks all eight themes in both modes.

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
error and changes nothing.

Cases of the Python suite (`tests/rendered/`) the Rust one doesn't port, and why:

- the date picker's zones and dismissal: the Rust app uses the platform's own date input, which draws outside the page;
- layout-only checks (sizes, gaps): the baselines cover them;
- the leader picker's asynchronous `on_pick`: the Rust picker picks synchronously.

Android's back button is the app's to answer: `packaging/android/MainActivity.kt` (copied over dx's own by
`packaging/android/activity.py` before Gradle runs) asks the page through `window.timtapperBack()`
(`crates/ui/workspace/src/back.rs`): an event returns to the screen before it, a tab says "Press back again to exit"
and a second press within two seconds moves the app to the background (the activity is never finished: tao
can't survive its activity being destroyed).

Android destroys and recreates an activity for every configuration change it doesn't declare, and tao can't survive
that either: dx declares only rotation and the keyboard, so a SIM or network change, a new language, dark mode or the
font size aborted the app (seen at start on a freshly booted emulator, when the SIM's MCC/MNC arrive).
`packaging/android/activity.py` declares them all (`CONFIG_CHANGES`). Dark mode then needs telling: the WebView takes
`prefers-color-scheme` from the app's light theme, never the phone, so the page root's `data-system` carries the
phone's setting (the activity's `systemDark`, read at start by `crates/platform/android/src/system.rs`, and set again
by its `onConfigurationChanged`), and System mode's CSS follows it (`Theme::css`).

Android can still destroy the activity without a configuration change: swiped away in Recents, low memory, or
Developer options' "Don't keep activities". tao 0.34 can't outlive its activity: once `WryActivity.onDestroy` tears
it down, the app's threads abort on a destroyed mutex (seen 2026-12-08 on a removed task), and a recreated activity
would start the app's `main` again in the same process (tao's `create`; its destroy event is "not used by event loop
yet"). So `MainActivity.onDestroy` stops the background work, then ends the process before that teardown: the next
open is a fresh start, on the tab last shown (saved on every tab change, `prefs::TAB`); an open event's screen is not
reopened. `test_removing_the_app_from_recents_stops_its_work_ends_it_cleanly_and_it_reopens_on_its_tab`
(`tests/rendered_rust/test_rs_android_system.py`) removes the app's task as Recents does and checks "stopped" in the
log, the process gone with none of its lines in `logcat -b crash`, and the app reopened on its tab. "Don't keep
activities" itself couldn't be switched from adb on the API 34 emulator (2026-12-08): after `settings put global
always_finish_activities 1`, Home left the activity alive, and the Developer options page opened as disabled.

The update banner sits in each screen's sticky top area with the title bar (`.top-area`: the tabs' shell and the
event page), so it stays in view as the page scrolls.

Start-up, measured 2026-12-02 from launch to the events list on Python-era data (Python 1.5.0 against the Rust slice;
Android on the `generic_phone_api34` emulator, web throttled to 18 Mbit/s, medians of five):

| Target                              | Python | Rust   |
|-------------------------------------|--------|--------|
| Android, cold start                 | 2.95 s | 2.38 s |
| Android, first launch after install | 28.4 s | 4.5 s  |
| Windows, cold start                 | 1.33 s | 0.43 s |
| Web, first visit                    | 16.2 s | 1.47 s |
| Web, repeat visit                   | 5.2 s  | 1.34 s |

## Run on desktop

```sh
uv sync
uv run flet run
```

Run it from the repository root, so dev data goes to `.flet/storage/` (git-ignored) and not into the folder that gets
packaged. `uv run timtapper` also works and stores data in `~/.timtapper/`.

Environment variables:

| Variable | Default | What it does |
|---|---|---|
| `LOG_LEVEL` | `INFO` | Log level of the `timtapper.*` loggers (`DEBUG`, `INFO`, `WARNING`, `ERROR`); an unknown one falls back to `INFO` with a warning |
| `FLET_APP_STORAGE_DATA` | `~/.timtapper` | Where the database and downloaded portraits live; `flet run` and packaged builds set it |
| `FLET_APP_STORAGE_TEMP` | system temp + `/timtapper` | Where share cards and backup exports are written before the share sheet takes them |

## Build for Android

```sh
uv run python scripts/build_android.py            # Google Play bundle: dist/timtapper-<version>.aab
uv run python scripts/build_android.py apk        # sideloading: dist/timtapper-<version>-<abi>.apk
uv run python scripts/build_android.py universal  # sideloading, every ABI: dist/timtapper-<version>-universal.apk
```

The universal APK is about 2.5× the size of a per-ABI one (157 MB for 1.2.1), over GitLab's 100 MB release-attachment
limit: upload it to the project's generic package registry and link that from the GitLab release instead.

Don't call `flet build` directly for a release: it signs with the debug key.

**Signing.** Both are signed with the upload key, kept outside the repository at `../secrets/timtapper-upload.jks`
(alias `upload`), with its password in `../secrets/timtapper-upload.pass`. To use a key elsewhere, set
`FLET_ANDROID_SIGNING_KEY_STORE`, `FLET_ANDROID_SIGNING_KEY_ALIAS` and `FLET_ANDROID_SIGNING_KEY_STORE_PASSWORD`.
Without a key the script stops rather than fall back to the debug key, which Google Play rejects, and after the build
it checks every file carries the upload key's certificate. Losing the key store blocks every Play update until Google
resets the upload key, so keep a copy off this machine.

**Version codes** come from the version: 1.1.0 becomes 101000000. The last four digits leave room for the offset
`--split-per-abi` adds to each APK, so every APK of a release sorts above those of the one before (the universal APK
takes the plain code, below that release's per-ABI ones but above every APK of the release before). The script deletes
`build/aab/` or `build/apk/` first, so no stale per-ABI APK is left behind.

APKs up to 1.1.0 were signed with the debug key. Android won't update them in place: export a backup, uninstall,
install the new APK, then restore.

## Build for Windows

```sh
uv run python scripts/build_windows.py    # build/windows + dist/timtapper-<version>-windows-x64.zip and -setup.exe
```

`flet build windows` makes a folder, not a single file: `timtapper.exe` is a small launcher that needs the Flutter
engine, the plugin DLLs and the bundled Python beside it. The script packs that folder twice: as the portable zip, and
as an installer compiled by Inno Setup from `scripts/timtapper.iss`. The installer installs for the current user by
default (no admin prompt), adds a Start-menu entry, an optional desktop shortcut and an uninstaller, and on an upgrade
replaces the bundled Python and app code whole. The app's data lives elsewhere, so upgrading or uninstalling keeps it.
Never change the `AppId` in the `.iss`: Windows matches upgrades on it.

Before packaging, the script deletes the debug build of each Python extension module that flet ships next to the
release one (`DLLs/<name>_d.pyd`, about 9 MB). Attach both files to every release.

## Build for the web

```sh
uv run python scripts/build_web.py              # build/web + dist/timtapper-<version>-web.zip
uv run python scripts/build_web.py --publish    # ...then force-push it to the `pages` branch
```

`flet build web` turns the app into a static site whose Python runs in the browser on Pyodide. What the script
changes after it, all in `finish_site`:

- **The Python archive.** flet leaves `assets/` out of it, but the app reads `leaders.json` and its fonts from disk, so
  they go back in. What the browser doesn't need at start stays out (`UNUSED`, `LATER`): SQLAlchemy's and Alembic's own
  test suites, the Windows launchers in `bin/`, Pillow, and the bundled portraits, whose names go in instead
  (`assets/leaders/bundled.txt`). On the web `core.web.RenderDeps` loads Pyodide's own Pillow (the same version) the
  first time a share card or a leader update needs it, and fetches the portraits from the site's `leaders/` in the
  background after startup (`portraits.fetch_listed`); the page itself shows them from there. 9.4 MB became 7.1 MB.
  SQLAlchemy's other dialects can't go: importing Alembic imports every one's DDL module.
- **Python starts with the page** (`prestart_python`, `scripts/prestart/`). flet's `python.js` starts the Python worker
  only once Flutter has started, and the worker then loads Pyodide and downloads the archive one after the other. The
  patched `python.js` starts the worker first thing; it loads Pyodide and fetches and unpacks the archive at once,
  while Flutter downloads and starts, and when Dart connects it takes that worker over and the boot skips the
  download. (`<link rel="preload">`s did this before, and went unused: a worker's fetch can't use a page's preload.)
- **Python starts from a snapshot** after the first visit. Starting Python and importing the app takes about 3 s of
  CPU; after such a start the worker imports the app's module (not running it), keeps Pyodide's memory snapshot in
  Cache Storage (`timtapper-python`, ~55 MB), and boots on. The next visit restores it in about 0.15 s; only the files
  are not in it, so the archive is still unpacked. It's Pyodide's experimental `_makeSnapshot`/`_loadSnapshot`, and
  two things it needs aren't obvious: Python must hold no JS object when the snapshot is taken (flet's stdout/stderr
  functions go in afterwards, and flet's boot waits for the prestart before it registers `flet_js`), and Pyodide
  restores into its default-sized memory, so the worker grows it first. And in a Pyodide made to be snapshotted,
  the `js` module's getters fail ("Illegal invocation"): reach the page through `pyodide.code.run_js` instead. A snapshot is restored only for the archive it
  was made from (a BLAKE3 key the build writes into `python.js`) and the Pyodide that made it; one that fails to
  restore is dropped, and Python starts afresh.
- **The service worker** (`add_service_worker`, `scripts/sw/`). GitHub Pages lets browsers keep a file 10 minutes. The
  service worker keeps every file of the build (`kept_files`) and serves them, the page included, from that build's
  cache. A new build is a new `sw.js` (its id is a BLAKE3 digest of the site): the visit that finds it fills the new
  cache in the background, and a page that opens with it waiting has it take over and reloads once. It registers only
  once the app says it's ready, so a first visit doesn't download everything twice. Flutter's own service worker
  (deprecated, empty, and waited for for up to 4 s before Flutter started) is taken out.
- `index.html` asks for the archive with `?v=<version>`, and paints the web shell first (below).

At 18 Mbit/s a first visit is ready in 11.6 s (16.2 s before these); a repeat visit in about 1 s, where it took 4.
`[tool.flet.web]` in `pyproject.toml` sets the `/timtapper/` base path and `#` routes, so a reload on any screen only
ever asks the host for `index.html`.

**The web shell.** On a first visit Python takes seconds to start in the browser, so the page doesn't wait for
it. `index.html` carries `scripts/shell/` inline and paints a read-only copy of the app's screens at once:
what the app saved on the last visit, or on a first visit the empty app, built with the site in light and dark.
`ui/shell.py` writes that copy: after every change (a commit that wrote, a new language or theme, a screen change) it
builds each screen the app can open at startup — the three tabs and every event — with the app's own `build_view`,
and saves the control tree as JSON in the browser's IndexedDB (`ShellStore` in `core/web.py`), with colours resolved
and icons by name (the build adds the codepoints of every `ft.Icons` the code names, read from Flutter's
`icons.dart`). An event's screen is rebuilt only when it or the look changes, and the digests are saved with the
copy, so a new visit picks up where the last left off. `scripts/shell/shell.js` draws the tree with flexbox under
Flutter's Material 3 sizes at web (compact) density; tabs, events and back work in the copy, a tap that needs the app
shows *Opening…*, and *New event* queues `#/new` (`NEW_ROUTE`, which starts one event, once). When the app has drawn
its first screen it says so on a `BroadcastChannel`, with its route; the page sends it to the screen the copy shows if
that's another one, and fades the copy out. The driven test builds go without it (`finish_site(shell=False)`):
nothing in them says when they're ready. `tests/web` checks it in Chrome: the empty app on a first visit, your events
on the next, opening one in the copy, the tabs and *New event*.

PIL is imported only where it's used (a share card through `AppContext.share_card`, a leader update), never at
module level: the web archive doesn't carry it. `tests/test_startup_imports.py` fails if it, or a library test suite,
comes back into the startup path of the app or of the driven test app.

`--publish` pushes the site as the single commit of the `pages` branch on `github`, `gitlab` and `codeberg`, served at
[timtapper.breren.com](https://timtapper.breren.com/), [ran-n.codeberg.page/timtapper](https://ran-n.codeberg.page/timtapper/)
and [ran-n.gitlab.io/timtapper](https://ran-n.gitlab.io/timtapper/). Publish after each release, from its tag.
Codeberg serves the build as it is, under `/timtapper/`; GitHub's copy is rebased to `/` and carries a `CNAME` file
naming the domain (`PAGES_HOSTS` in `scripts/build_web.py`). GitLab serves only what a CI job publishes, so its copy
carries a `.gitlab-ci.yml` whose `pages: true` job publishes the files as they are (Settings → Pages: access for
everyone, unique domain off, so it's served under `/timtapper/` like Codeberg). GitLab deploys a finished job late:
twenty minutes, or not until the next pipeline on `pages` starts. If the mirror still serves the old copy after half an
hour, start one (`glab api -X POST "projects/87493519/pipeline?ref=pages"`): the waiting job is deployed at once. `build/web` and the release's web zip keep `/timtapper/`.

GitHub Pages: Settings → Pages, branch `pages`, root, custom domain `timtapper.breren.com`, HTTPS enforced. The domain
is a DNS-only (not proxied) Cloudflare `CNAME` from `timtapper` to `ran-n.github.io`, so GitHub can issue its
certificate; the old `ran-n.github.io/timtapper/` redirects there.

In the browser the file system is in memory: `core/web.py` mounts the data folder on IndexedDB, loads it before the
database opens and saves it after every commit that wrote (reads commit too, and used to save the whole file again). Sharing hands the browser the file's bytes rather than its path, and
falls back to a download.

## Tests

```sh
uv run pytest                            # unit, DB, migrations, widget tree, property, regression
uv run pytest --cov                      # same, failing below 100% branch coverage
uv run pytest -m "live and not desktop and not web and not android"   # the real optcgapi.com and Limitless (~40 s)
uv run pytest -m desktop                 # every UI test on Windows (takes over mouse and screen ~8 min)
uv run pytest -m web                     # every UI test in headless Chrome (~5 min)
uv run pytest -m android                 # every UI test on the Android emulator (~12 min)
uv run pytest -m live                    # the live tests, a real click on Update leaders on every target included
uv run ruff format src scripts tests && uv run ruff check src scripts tests
```

**CI.** `scripts/ci.sh` runs what CI runs on every push to `main` and every pull/merge request on GitHub
(`.github/workflows/ci.yml`), GitLab (`.gitlab-ci.yml`) and Codeberg (`.forgejo/workflows/ci.yml`, once Actions is
enabled): a locked `uv sync`, `ruff format --check`, `ruff check` and `pytest --cov`. The `live`, `desktop`, `web`
and `android` tests stay local; all of them pass before a version bump.

**Live tests** check what mocks can't: that the card lists still parse and still hold every bundled leader and set,
that card images still download and crop, that a full sync fills a real database, and that Update leaders and the
startup check work end to end.

**Regressions.** Every bug fix comes with a test marked `regression` that says what used to go wrong.

**Golden files.**
- Backups: `tests/backup/golden/v3.json` pins the current shape, so a change fails until `VERSION` is bumped; every
  older file (`v1.json`, `v2.json`) must still restore.
- Share cards: each is rendered from fixed data and compared with an approved image in `tests/share/golden/`.

**Every UI target gets the same tests.** The app ships to Windows, the browser and Android, and each one runs the
same rendered suite plus its own platform checks; a target with fewer tests than the others is a gap.

**Rendered tests** (`tests/rendered/`) start the real app on demo data (`scripts/demo_driver.py`), tap it for real
and check the captured pixels and what the app stored: badges side by side, die pips, the picker's dots on one line
at 360 dp, portrait frame bands, theme swatches, tap-cycling, the round editors, typing in the header, dialogs, picker
filters and theme switching. Each test runs once per target (`tests/rendered/targets.py`):

| Target | Marker | The app | Input |
|---|---|---|---|
| desktop | `desktop` | `scripts/app_driver.py` in a Windows window | real mouse and keyboard (`scripts/app_window.py`) |
| web | `web` | the driven web build in headless Chrome | Playwright touches, keys and wheel |
| android | `android` | the driven APK on an emulator | adb touches, keys and drags (`scripts/android_phone.py`) |

The web and Android targets run driven builds: the real app built by `flet build` with the demo driver inside,
started from `scripts/driven_main.py`, polling the test harness for commands (`scripts/serve_site.py`). Build them
first, and again after changing the app:

```sh
uv run python scripts/build_driven.py           # build/driven/web and build/driven/timtapper-<version>-driven-x86_64.apk
```

Captures are shrunk to dp and taps scaled back up, so the tests pass at any pixel density; the browser and the phone
get the desktop window's client area (396 x 853 dp, 344 dp wide at the 360 dp minimum). Phones lay controls out
roomier than desktops, so a test that needs something below the fold scrolls until it's there (`locate.scroll_until`)
instead of assuming how much fits. Whole screens are compared with baselines, one set per target in
`tests/rendered/baselines/<target>/` (desktop: one per display scaling, `desktop/scale-125/` at 125%), including
every screen in Spanish and Galician at 360 dp (the longest labels). Keep the desktop window uncovered while it runs.

The Android target uses the running emulator or device, or boots the generic `generic_phone_api34` AVD (Pixel 7,
API 34, x86_64; another with `TIMTAPPER_AVD`) headless and shuts it down afterwards. It installs the driven APK as its
own app (`com.breren.timtapper.driven`), and puts back everything it changed: the app, the port mapping, the display
size and the on-screen-keyboard setting. adb can only type ASCII, so the one test that types a non-ASCII name types
an ASCII one there.

**Platform checks** test what only that platform's own build shows, against the last release build of each:

- `tests/desktop/` (marker `desktop`): `main.py` on a fresh data folder. Events survive the app being killed and
  started again; Share reaches Windows' share or save dialog; a backup restores through Windows' Open dialog and
  stays. The app keeps your saved theme, so close a running timtapper first.
- `tests/web/` (marker `web`): `build/web` under `/timtapper/` in headless Chrome. Events survive a reload on an inner
  screen; sharing downloads the card where the browser has no Web Share API; a backup exported in one browser
  restores in another and survives its reload.
- `tests/android/` (marker `android`): `dist/timtapper-<version>-x86_64.apk`, read through its log in logcat. Events
  survive the process being killed; Share opens Android's share sheet; a backup restores through Android's own file
  picker and survives a restart.

After an intended visual change, rerun the share-card or rendered tests with `TIMTAPPER_UPDATE_BASELINES=1`, review
every rewritten image and commit it.

## README screenshots

```sh
python packaging/screenshots.py
```

Writes `assets/screenshots/<screen>.svg` from the reviewed Android baselines (`tests/rendered_rust/baselines/android/`,
listed in the script's `SHOTS`): each SVG holds the light and the dark capture, scaled to 540 px wide and reduced to
256 colours, and shows the one the reader's colour scheme asks for, on GitHub, GitLab and Codeberg alike (a
`<picture>` would show only the light one on the last two). Run it after updating those baselines:
`packaging/tests/test_screenshots.py` fails while an SVG is older than its baselines. The SVGs are marked `-diff`
in `.gitattributes`.

The README's fixed badges are shields.io's output saved once in `assets/badges/` (GitHub's image proxy sometimes
timed out on shields.io); only the version badge loads live. To change one, fetch the new badge through a proxy
(`curl -x socks5h://127.0.0.1:9050 -o assets/badges/<name>.svg "https://img.shields.io/badge/..."`). The footer's
`assets/breren-logo.svg` is Breren's original logo, unchanged (the same file as the About section's).

The Python app's `scripts/make_screenshots.py` still writes `docs/screenshots/` for the main branch's README.

## Leader catalogue and portraits

Installed apps fetch new sets themselves, so this only matters for fresh installs: run it before a release.

```sh
uv run python scripts/build_leaders.py           # --force re-crops every portrait
```

It rewrites `leaders.json` (including the set ids the app compares against to spot a new release, and each set's
release date) and adds a portrait to `assets/leaders/` for every leader that lacks one.

**Face positions.** Each portrait is cropped around the face position set for that card in
`scripts/portrait_crops.json`: `{"OP01-001": [cx, cy, side]}`, as fractions of the card width. Automatic face
detection found only 6 of 138 faces in One Piece card art, so positions are set by eye. A card with two characters
(e.g. ST22-001 Ace & Newgate) takes a list of boxes, `[[cx, cy, side], [cx, cy, side]]`, and each face fills one
vertical strip. A new leader without an entry gets the default upper-middle crop and a warning: add an entry and rerun
with `--force`.

**Watermarks.** Where the card image's "SAMPLE" watermark crosses a face, `scripts/portrait_overlays.json` locates it
and it's removed before cropping, either as letter boxes (`{"ST22-001": [[x0, y0, x1, y1], …]}`, same units) or as
the whole word (`{"OP09-001": {"word": [x, y, width]}}`, top-left corner and width), drawn with the letter shapes in
`scripts/watermark.png`. Its place and size differ per card, so each entry is measured by hand. On most cards it's
see-through and the art under it is recovered exactly; on a few (OP02-049, OP04-019, OP05-041, OP05-060) it's solid
white, and `"opaque": true` paints the letters over from the surrounding art instead.

## Other scripts

- `scripts/make_icon.py`: app icons, `logo_mark` and the `docs/logo.png` wordmark.
- `scripts/make_bye_joker.py`: renders `scripts/bye_jester.svg` to the app's bye PNG.

## Project layout

```
src/timtapper/      Flet app root (flet build packages this folder)
  main.py           entry point: open DB, migrate, sync leaders, route
  catalog/          leader catalogue: optcgapi + Limitless parsers, bundled list, repository, portraits, daily sync
  events/           events and rounds: CRUD as plain dataclasses
  core/             logging, storage paths, the web build's browser storage and shell store (web.py), errors, version
  stats/            pure stat functions (records, splits, matchups)
  share/            Pillow share cards + share-sheet/save delivery
  backup/           JSON export/import
  db/               SQLAlchemy models, Alembic migrations
  i18n/             en/es/gl tables keyed by English source strings
  ui/               screens (events, event, stats, settings), picker, widgets, the web shell's screen copies (shell.py)
  assets/           fonts, icons, logo_mark, bundled leaders.json + leaders/*.webp portraits
scripts/            build_leaders, build_android, build_windows (+ timtapper.iss), build_web, build_driven,
                    make_icon, make_screenshots,
                    make_bye_joker, demo_driver (the demo data and driver commands), app_driver + app_window
                    (desktop), driven_main + serve_site (web, Android), android_phone (adb), ci.sh;
                    shell/ (the web shell's script and style, inlined into index.html by build_web)
docs/               logo.png (the README's header), screenshots (the main branch's README), these docs
assets/             screenshots/ (the README's light/dark SVGs), badges/ (its fixed badges), breren-logo.svg
                    (its footer), licences/, data/ (leaders.json), fonts/
tests/              mirrors src/timtapper; rendered/ drives the real app on every target (markers `desktop`,
                    `web`, `android`); desktop/, web/ and android/ check each platform's own build
```

## Third-party art

The jester standing in for a bye's opponent is adapted from Microsoft's
[Fluent Emoji](https://github.com/microsoft/fluentui-emoji) "Joker" (MIT License, © Microsoft Corporation; the notice
ships as `src/timtapper/assets/LICENSE-fluent-emoji.txt`).

The Rust app's icons are Google's [Material Icons](https://fonts.google.com/icons), the same glyphs the Python app drew
through Flet: `packaging/icons/subset_icons.py` cuts the font Flutter ships (`bin/cache/artifacts/material_fonts`)
down to the names in `packaging/icons/icons.txt` and writes `crates/app/timtapper/assets/fonts/material-icons.woff2`
and the constants in `crates/ui/shared/src/icons.rs`; the licence Flutter ships with the font travels beside it as
`material-icons-LICENSE.txt`. To add an icon, add its Flutter name to `icons.txt` and run, from the repository root:

```sh
uv run --no-project --with fonttools --with brotli python -I packaging/icons/subset_icons.py <flutter>/bin/cache/artifacts/material_fonts
```

### The leader catalogue builder

Before a release, refresh the bundled catalogue and portraits so fresh installs start current:

```sh
cargo run -p timtapper-leaders -- --proxy socks5h://127.0.0.1:9050          # only missing portraits
cargo run -p timtapper-leaders -- --proxy socks5h://127.0.0.1:9050 --force  # re-crop every portrait
```

It fetches only through a `socks5h://` proxy (Tor's, for one; `TIMTAPPER_PROXY` instead of `--proxy`), never from
this machine's own address, and refuses to run without one: `socks5h` also leaves the name lookups to the proxy.
`crates/platform/catalog_fetch/tests/fetch/proxy.rs` proves it with a stub SOCKS5 proxy: every request reaches it with
the host's name (a `.test` name that never resolves here), never an address, and with the proxy down the fetch fails
as a network error while the site, up on this machine, is never reached. It
writes `assets/data/leaders.json` (laid out byte for byte as the Python builder did) and
`crates/app/timtapper/assets/leaders/<code>.webp` (inside the app crate, the only place `asset!` bundles from)
(quality 82, as before), cropping each card at its face in `crates/tools/leaders/data/portrait_crops.json` and
lifting the "SAMPLE" watermark placed in `portrait_overlays.json` (`watermark.png` is the word's mask). A card with
no placed face gets the default crop and a warning: add it to `portrait_crops.json` and run with `--force`.
