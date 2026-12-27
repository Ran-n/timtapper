<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 08:39:20.184435
+ Revised: 	2026/12/27 06:08:12.273866
-->

# Design decisions

Why timtapper is built the way it is. Newest first.

## 2026-12-01: rewrite in Rust + Dioxus

**Decision.** The app is being rewritten in Rust with Dioxus 0.7. The goal is speed. Today everything feels slow, and app start most of all. One codebase covers all three current targets: Android, Windows and the browser (wasm).

**Options weighed.** Slint is fast, but its web target is less polished and it styles with its own DSL. egui starts instantly but looks like a tool, and restyling it to the current design is hard. gpui is desktop only, so choosing it would mean dropping the browser version. Dioxus won because it reaches all three targets and its CSS styling carries the current look over most easily.

**Rollout.** The Rust app was built on its own branch until it had full parity: every feature, every locale, and builds, signing, the updater and tests on every target. It had to read existing user data, and then replaced the Python app in one release; until then `main` stayed the shipped Python + Flet app. The first slice was built and measured first (faster on every target). It shipped as 2.0.0.

**Source tree.** No layout for Dioxus existed, and Dioxus 0.7's docs give no multi-crate app layout. The approved tree is the Rust + gpui layer tree with Dioxus in place of gpui:

```
timtapper/
├── Cargo.toml        workspace: crates/*/*, shared lints
├── crates/
│   ├── app/timtapper/  main per platform, logging, wiring, Dioxus.toml, migrations at start
│   ├── model/          no dioxus, no rusqlite
│   │   ├── events/     events, rounds, games, rules
│   │   ├── stats/      records, matchups, splits
│   │   ├── catalog/    leaders, sets, colours
│   │   ├── backup/     JSON backup format (reads old ones)
│   │   ├── share/      share-card layout + raster (tiny-skia)
│   │   └── i18n/       every locale
│   ├── ui/             Dioxus components (signals, one-way)
│   │   ├── shared/     theme light+dark, widgets, icons
│   │   ├── workspace/  shell, nav, About, updater UI
│   │   └── events/  event/  stats/  settings/
│   ├── platform/
│   │   ├── storage/    SQLite: rusqlite native; SQLite on wasm + IndexedDB (same file bytes)
│   │   ├── share_sheet/ Android JNI, Windows, web download
│   │   ├── android/    JNI helpers: activity, files folder, intents
│   │   └── paths/  updater/  catalog_fetch/
│   └── tools/leaders/  catalogue builder
├── assets/  docs/  packaging/{android,windows,web}/
└── .github/workflows/
```

- **Dependency direction**, enforced by crate dependencies: `app` → all; `ui` → `model`, `platform`, dioxus; `model` → `model` only; `platform` → `model`, OS.
- **Deviation from the base layer rules.** `platform/storage` implements the model's repository traits, so `platform` depends on `model`. This keeps the database driver out of the model crates, as in the approved Rust + axum tree.
- **Deviation from the Cargo reference**, as in the gpui tree. The reference advises a flat `crates/`; here group folders sit inside it, one per layer.
- **UI pattern.** Dioxus signals with one-way flow. A component reads model state and keeps only view state. It calls the model or dispatches an action, and never changes another component.

**Hard constraints for the rewrite**

- Existing data must survive the switch. The Rust app opens the current SQLite file in place, schema at Alembic revision 0006, and imports every JSON backup format the Python app reads.
- Android: an upgrade must keep user data. That requires the same package id and signing key, and reaching the data folder Flet used.
- Web: today the SQLite file's bytes live in IndexedDB (`src/timtapper/core/web.py`). The Rust web build keeps that, so browser users keep their events.
- Share cards: Pillow is replaced by a Rust rasteriser that runs on wasm and Android with the bundled fonts.
- "Fast" is measured. Take the Python app's cold-start times on each target before porting. If the first Rust slice doesn't beat them on Android and web, stop and rethink.

## 2026-12-02: the global standards, applied to the Rust app

An audit against the global rules (TODO item "Check the project against the global standards") filed every gap as
its own TODO item. These are the decisions it needed:

- **No licence key (Clavren).** The rule asks every app for a licence key. timtapper is free, keeps everything on
  the device and has no account, so a key would only stand between a player and their own match log. The user
  exempted it on 2026-12-02.
- **No hidden mode.** The tray, close-to-tray and start-at-logon rule is for desktop apps with background work.
  timtapper does nothing while closed; the daily leader check runs while it is open.
- **Out of sight is not closed (2026-12-27).** The user asked for imports and live events to go on while the app waits in
  Android's recent apps, where everything used to stop. A foreground service holds the app for as long as there is such
  work, and no longer; swiping the app away still ends it all. Its type is `dataSync`, whose limit of six hours out of
  sight (Android 15 and later) a long event can reach: `specialUse` has none, but Google Play reviews each use of it.
- **No Refresh button on TCG+ events (2026-12-27).** The user asked for every event to be read again by itself instead.
  Reading them all for ever would hammer TCG+, so an event is read daily until a week after its day, and then only when
  it is opened, at most daily (`crates/ui/tcg_plus/src/stale.rs`).
- **Open: the leader check goes direct.** The rule asks apps that fetch third-party data to default to a proxy route.
  The installed app's daily check and "Update leaders" ask optcgapi.com, Limitless TCG and GitHub from the player's own
  address; only the developers' tool (`timtapper-leaders`) requires a proxy. The user was asked in December 2026
  whether to keep this and hasn't answered, so it stays as it is.
- **The updater runs on Windows and Android.** On Android a verified APK goes to the system installer; the web
  version updates through its service worker. Decided by the user on 2026-12-02.
- **The Windows data folder moves to `%APPDATA%\Breren\timtapper`.** Flet left Flutter's template vendor "Your
  Company" in the path; Breren is the publisher. The Rust app moves the old folder on first start.
- **Rust + Dioxus is an approved skeleton** in the global source-organisation rule (approved 2026-12-02), with this
  tree as its first instance.
- **Supported platforms are Android, Windows and the web.** Linux and macOS builds are not made, so the build matrix
  covers those three.
- **Share cards never cut text with "…".** The Python cards ellipsize as a last resort; the Rust cards shrink, wrap
  and grow instead, as the project spec says.


## 2026-12-23: a Windows app id is registered by its first toast

- **The notifier's setting check does not gate a new app id.** Windows answers `Element not found` to
  `ToastNotifier.Setting` for an app id it has no record of, and the record is made when a toast is accepted: `Show`
  succeeds at once after the Start-menu shortcut is written, with or without a wait. Treating that answer as a refusal
  made the first toast fail every time, for the test and the real app alike. The check now passes that one answer on to
  `Show`, which still reports a real refusal; a setting of "off" still fails before the toast.
