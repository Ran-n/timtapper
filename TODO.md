<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 17:36:52.145973
+ Revised: 	2026/12/23 23:21:06.567099
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **6** | **2** |

Next item number: 62

## Index

- [25. Rust build: Windows, updater and CI](#25-rust-build-windows-updater-and-ci)
- [27. Register the app with Google's Android developer verification](#27-register-the-app-with-googles-android-developer-verification)
- [31. Check the TCG+ live follow-up at a real event](#31-check-the-tcg-live-follow-up-at-a-real-event)
- [59. A Google Play bundle without the updater](#59-a-google-play-bundle-without-the-updater)
- [60. Reopening right after a swipe-away](#60-reopening-right-after-a-swipe-away)
- [61. The page's own colour before the web app appears](#61-the-pages-own-colour-before-the-web-app-appears)

## Adding an item

- Write for someone who has never seen the conversation: what happens today,
  what should happen instead, and why each non-obvious decision was made.
- Be concrete: real file paths, names, sizes, colours, keys. No open "maybe";
  if the implementer must choose, say how to choose and how to check.
- Use the template below. Implementation is a numbered list of steps in the
  order to do them; Done when is a checklist.
- Number it with "Next item number" above, then increase that number.
- File order is priority: the first item is the next one to do.
- Numbers ascend in file order. Deleting leaves a gap; when adding at the top
  or moving an item breaks the order, renumber every item in file order (from
  the lowest number in use) and update every reference to them.
- Keep the Index in file order: one `- [<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled, moved or deleted.
- Screenshots go in `docs/todo/<n>-<slug>.png`, linked from the item.
- Split anything bigger than one sitting into items that ship alone.

## Implementing an item

1. Read the whole item and every file it names; check `git status` first.
2. If the code has drifted from the item, adapt and note it; if the item
   contradicts a newer decision, ask before building.
3. Do the Implementation steps in order.
4. Write the listed tests, plus any others the change needs.
5. Lint, format, update file headers and run the full test suite until clean.
6. For visible changes, run the app and check it in the states the item names.
7. Update the listed docs; write the changelog line when committing.
8. Tick every Done when line, with evidence.
9. Delete the item, its Index line and its screenshots; add follow-up work as
   new items (here if it's planned, in `BACKLOG.md` if not).

## Template

```markdown
## <n>. <short imperative title>

**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Behaviour
- One bullet per case, edge cases included.

### Out of scope
- What this item deliberately doesn't change.

### Implementation
1. `<path>`: what changes and why.

### Tests
- `<test file>`: each case and what it proves.

### Docs
- `<doc file>`: what to change. Changelog: "<line>".

### Done when
- [ ] Checkable result.
```

---


## 25. Rust build: Windows, updater and CI

**Why:** the Python app ships `timtapper-<version>-windows-x64.zip` and a per-user
`timtapper-<version>-windows-x64-setup.exe` (Inno Setup, the Python app's `scripts/timtapper.iss`) but has **no in-app updater**
(checked 2026-12-02: nothing in `src/` or `scripts/` asks a forge or checks a signature; `ui/leader_updates.py`
only refreshes the leader catalogue). So no copy in the field looks for any file name, and no bridge or old-name
files are needed. The Rust app needs the build matrix and updater of the user's
standards for every app. On 2026-12-02 the user decided the updater runs on Android too.
**Goal:** the Rust app ships a portable exe and an installer for Windows, updates itself on Windows and Android,
and CI builds, tests and drafts every release.

### Behaviour
- Assets `timtapper-<version>-windows-x86_64-portable.exe` (one file, installs nothing) and
  `timtapper-<version>-windows-x86_64-setup.exe`, each with `.b3` and `.minisig`. The installer is per user into
  `%LOCALAPPDATA%\Programs\Timtapper`, no elevation, the same binary renamed `timtapper.exe`, publisher Breren,
  Start menu entry, optional desktop shortcut (off by default), listed as plain `Timtapper`; it keeps
  `AppId={{C05E84E0-BC94-4C61-91D8-AFDD3726A92E}` from the Python app's `scripts/timtapper.iss`, so it upgrades a Python install in
  place; uninstalling leaves the data.
- `timtapper --version` prints `Timtapper X.Y.Z`.
- Release builds get `TIMTAPPER_RELEASE_TARGET=<target>` (`windows-x86_64`, `android-arm64-v8a`, ...); a build
  without it is a build from source, never offers updates, and About says "built from source".
- The updater follows the user's updater standard section by section: it asks GitHub and then GitLab for the
  latest published, non-pre-release release; downloads only an asset whose `.minisig` (minisign format, release
  public keys compiled in and printed in the README) and `.b3` both verify; never offers a downgrade. Windows:
  swaps the running exe and restarts; an installed copy corrects its installed-app record's version at the next
  start. Android: writes the verified APK into a PackageInstaller session (`REQUEST_INSTALL_PACKAGES`,
  `packaging/android/UpdateInstaller.kt`). Web: no updater UI; the web release's service worker updates it (`packaging/web/sw.js`).
- **Settings › Updates**: check now, automatic daily check (on by default, remembered), the update banner, the
  wording of the rule; every refusal (bad signature, wrong hash, no network) shown, never swallowed; every string
  in en, es and gl.
- One function builds every asset name (`crates/platform/updater/src/target.rs`); a tiny bin
  `timtapper-asset-name <target>` prints it for CI, so the names can't drift.
- Signing: `crates/tools/sign` (`timtapper-sign sign|verify`, minisign format). The key pair is made once; the
  secret key is to live GPG-encrypted in `~/.release-keys/timtapper-release-signing.key.gpg` for unattended
  signing, with the backup in the user's KeePass (the rule's "Release key custody"); still plain for now (Status,
  "Key custody"). It never goes to CI or a forge.
- CI on the tag `vX.Y.Z`, on GitHub Actions (GitLab CI runs only the Linux `check` job, decided 2026-12-14: its free
  minutes don't cover a release; GitLab releases are made by hand from the signed GitHub files): fail when the tag and the workspace version differ; clippy
  on three targets, tests, the coverage gate (`packaging/rust_coverage.py lines`); build each target; pinned `b3sum`
  and `b3sum --check`; the installer test; build attestation; a draft release `Timtapper X.Y.Z` with that version's
  CHANGELOG section, failing on a missing section or a wrong file count. No Codeberg CI
  (`.forgejo/workflows/ci.yml` is gone: Codeberg's runners stop at 10 minutes).
- No build-machine path in any artifact: release builds pass `--remap-path-prefix` for the workspace, `CARGO_HOME`,
  `RUSTUP_HOME` and the home folder, and `release_env.scrub` overwrites the asset source paths Dioxus keeps
  (`packaging/release_env.py`, `docs/development.md` "No build-machine path in a release").

### Out of scope
- macOS and Linux: not supported targets (the spec lists Android, Windows and the web).
- Old-name copies (`windows-x64`): nothing in the field looks for them.

### Implementation
1. `crates/platform/updater`: the module split of the rule's section 1 (forge clients for GitHub and GitLab,
   download, verify, install per target), plus `target.rs` and the `timtapper-asset-name` bin.
2. `crates/tools/sign`: `timtapper-sign`; make the key pair, put the public key in
   `RELEASE_KEYS` in `crates/platform/updater/src/signature.rs` and the README.
3. `crates/ui/settings`: Settings › Updates and the banner, strings in every locale file.
4. `crates/platform/android`: the install hand-off and the manifest permission (`packaging/android/activity.py`).
5. `packaging/windows/build-installer.py` and `packaging/windows/test-installer.py` per the build matrix rule's
   "Installer rules"; the `.iss` adapted from the Python app's `scripts/timtapper.iss` (same AppId).
6. `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.gitlab-ci.yml` for the Rust tree; delete
   `.forgejo/workflows/ci.yml`.
7. Release paths: the Windows build runs with `packaging/release_env.py`'s environment and `scrub`, and scans the
   portable exe and the installer's payload with its `scan` before signing.

### Tests
- Updater against a fixture release server: refuses a bad signature, a wrong hash, a missing `.minisig`, a
  downgrade and a pre-release; falls back to GitLab when GitHub fails; installs into a temp install and restarts;
  a source build offers nothing.
- `timtapper-asset-name` prints what `target.rs` builds for every target; the README's public key equals
  `RELEASE_KEYS` (`signature.rs`); `--version` prints `Timtapper <workspace version>`.
- The installer test script (refuses with a real install present, installs into a scratch folder, reinstall,
  uninstall leaves nothing) runs in CI.
- Rendered tests of Settings › Updates and the banner, light and dark.
- The portable exe and the installer pass `release_env.scan` (no home folder, no user name).

### Docs
- Branch `docs/development.md`: a "Releases" section (asset table, build and test installer commands, key
  handling, the numbered release steps of the rule); `README.md`: download table and the "Check that a download is
  genuine" block with the public key; the user guide: how updates work.

### Status (2026-12-11)
Built, tested and released in 2.0.0: the updater, Settings › Updates, `timtapper-sign`, the portable exe and the
installer (also over the Python 1.5.0 one), the end-to-end self-update on Windows and Android. The 2.0.0 files were
signed from the plain `~/.release-keys/timtapper-release-signing.key` (the user's choice on 2026-12-10). Open:
- **Key custody:** both key files are still plain in `~/.release-keys`, with a copy in a hand-over folder outside the repo, waiting for the user to save them in KeePass; then the signing key is GPG-encrypted to the
  CONTRIBUTORS fingerprint, the BLAKE3 round trip checked, and both plain files and the hand-over copies shredded
  (`shred -u -z -n 3`). Nothing is deleted before the user says both are saved.
- **GitLab:** no pipeline since 2026-12-23 (the free minutes kept running out); its releases are made by hand
  (`docs/development.md`, "Releases") and its copy of the site no longer updates.
GitHub's `ci` and `release` workflows passed on the trial branch and drafted the 2.0.0 release from its tag (the
build attestation failed twice on Sigstore's transparency log, a 500, and passed on the third run).

### Done when
- [x] A tag drafts a release with every asset, `.b3` and `.minisig`, on GitHub; GitLab's release is made by hand
      from the same files (decided 2026-12-14).
- [x] A 0.0.1 build updates itself to 0.0.2 from the fixture server on Windows (portable and installed) and on
      Android (2026-12-06: `packaging/tests/test_self_update.py` and `test_self_update_android.py`, debug builds of
      the driven app compiled as each version through `TIMTAPPER_TEST_VERSION`; release builds ignore the test
      overrides by design. It found and fixed a real bug: the downloaded APK was deleted before Android's installer
      read it, so no Android update could install).
- [x] The installer test passes, and the installer upgrades a Python 1.5.0 install keeping its data (2026-12-06:
      `test-installer.py` and `test-installer.py --over ../timtapper/dist/timtapper-1.5.0-windows-x64-setup.exe`).
- [x] `.forgejo/workflows/ci.yml` is gone.
- [x] `grep -ra` for the user name over the unpacked portable exe and installer finds nothing (2026-12-06, UTF-8
      and UTF-16, after `release_env.scrub`).

---

## 27. Register the app with Google's Android developer verification

**Why:** the user saw Play Protect's "may be harmful" / scan prompts installing the APK (2026-12-13). The APK asks
only `INTERNET` and `REQUEST_INSTALL_PACKAGES`, none of the permissions that make Play Protect block an install
(https://developers.google.com/android/play-protect/warning-dev-guidance); the prompts are the "unknown app" ones,
which appeals don't remove. Some releases are blocked outright all the same ("Harmful app blocked": 2.2.0 on
2026-12-14, 2.5.1 on 2026-12-21, on the user's own phone). The target SDK part is done (API 36 since 2.2.0, `packaging/android/sdk_level.py`).
Google's Android developer verification (Play Console › Android developer verification; register the package name
with the signing key's certificate, https://support.google.com/googleplay/android-developer/answer/16761053) ties
sideloaded apps to a verified developer.
**Goal:** the user decides whether to register `com.breren.timtapper`; if yes, it is registered under their verified
identity.

### Decision and facts (2026-12-22)
- The user chose to register ("Yes, guide me later").
- Release signing certificate (`apksigner verify --print-certs dist/timtapper-2.6.0-universal.apk`): DN `CN="Ran#",
  O=Breren`, SHA-256 `d2a29d8e18dd95808f1e5f0b4d31de2b2a8bf130361be47cf1b75c9dbf67fd6d`.
- Official steps (Android Developer Console, https://developer.android.com/developer-verification/guides/android-developer-console;
  package names, https://support.google.com/android-developer-console/answer/16640821):
  1. Complete the developer identity verification; package registration stays blocked until every step is done.
  2. Packages › **Register package name**: `com.breren.timtapper`, friendly name "Timtapper".
  3. Choose the signing key: the SHA-256 above. An already-installed package lists its eligible keys.
  4. For an existing package, prove ownership: the console gives a snippet for a file `adi-registration.properties` in
     the app's assets. Build and sign a release APK with it (with the same key) and upload that APK only for the
     check; it is not distributed.
  5. Status: In review, then Registered (e-mail). Since September 2026, certified devices install only apps
     registered to a verified developer.

### Implementation
1. The user does steps 1–3 in the console and passes on the snippet of step 4.
2. Add `adi-registration.properties` to the Android assets (`packaging/android/activity.py` copies assets; check where
   dx's Gradle project takes them), build a signed release APK (`packaging/android/build.py`), and give it to the user
   to upload. Keep the file in the repo only if the console says it must stay; otherwise remove it after.
3. When the status is Registered, record the date in `docs/development.md` ("Play Protect").

### Done when
- [ ] The user decided, and if yes the package is registered.

## 31. Check the TCG+ live follow-up at a real event

**Why:** the Bandai TCG+ link (2.6.0) was checked live on 2026-12-21 against two real past events (a 23-player
best-of-one Store Treasure Cup and a 1280-player Regional): dates, types, placements, rounds, standings with tiebreakers
and the registered deck's leader all import right (docs/development.md, "Importing TCG+ events"). What only a running
event shows was not seen yet: the live pairing's answer (`GET /api/user/pairing/{eventId}`: its fields, a bye, the
table), `event_result` while the event is still running, how top-cut rounds come back in `history` (round numbers past
the standings' `round_no`, best of three), and whether the standings change after every round.
**Goal:** at the user's next TCG+ event (ideally one with a top cut), the live follow-up works as designed and every
assumption above is confirmed or fixed.

### Behaviour
- Unchanged from 2.6.0: while an imported event that starts today is open, it refreshes every three minutes, keeps each
  round's standings and announces a paired round (table, opponent) and the end (your finish).

### Implementation
1. Before the event: the user imports it from Events › From TCG+ (entered events show there) and opens it on the phone.
2. During it: read the app's log (Settings › About › diagnostics, or `adb logcat` with the user's OK on their phone,
   target `timtapper::tcg_import` / `timtapper::tcg_plus`) for each live check: the pairing's fields, the standings'
   `round_no`, and that one table per round is kept.
3. After it: compare the stored rounds and standings with TCG+'s site; check a top cut's rounds are stored as top cut,
   best of three, with their results.
4. Fix what differs, with a regression test built from the recorded (anonymised) answer.

### Tests
- A regression test per finding, from the anonymised recorded answer.

### Docs
- docs/development.md "Importing TCG+ events": move each checked item from "Still unverified" to "Checked live".

### Done when
- [ ] A live event was followed to its end and every unverified item is checked or fixed.

---
## 59. A Google Play bundle without the updater

**Why:** Timtapper is to go on Google Play. The `.aab` that `packaging/android/build.py` makes today packs the same
native library and the same manifest as the APKs: the in-app updater and `REQUEST_INSTALL_PACKAGES`. Play forbids apps
that update themselves outside Play (https://support.google.com/googleplay/android-developer/answer/9888379), so that
bundle must not be uploaded as it is.
**Goal:** the `.aab` never looks for an update and doesn't ask for that permission; the APKs keep both.

### Behaviour
- Play's build: no update banner, no update check, and Settings › Updates says that Google Play updates the app.
- The APKs: unchanged.

### Out of scope
- The Play listing and the first upload.

### Implementation
1. `packaging/android/build.py`: build the native libraries of the bundle with `TIMTAPPER_RELEASE_TARGET=android-aab`,
   apart from the APKs' ones, and pack the bundle from those.
2. `packaging/android/activity.py`: leave `REQUEST_INSTALL_PACKAGES` (`PERMISSION`) out of the bundle's manifest.
3. `crates/app/timtapper/src/app.rs` (where `TIMTAPPER_RELEASE_TARGET` is read) and the updater: that target has no
   updater, as the web build has none.

### Tests
- `packaging/tests`: the bundle's merged manifest has no `REQUEST_INSTALL_PACKAGES`; the APKs' has it.
- The updater's tests: the `android-aab` target makes no request and shows no banner.

### Docs
- `docs/development.md` ("Releases"): the two builds and why. Changelog: "The Google Play bundle has no in-app updater."

### Done when
- [ ] `bundletool dump manifest` on the `.aab` shows no install permission, and its app makes no update request.

---

## 60. Reopening right after a swipe-away

**Why:** on Android, swiping Timtapper away in Recents and opening it again within about a second leaves it on its start
screen for good. Opening it once more, or swiping it away again, clears it. No data is lost. Measured on 2026-12-23 on
the API 34 emulator, five tries each: frozen 5 times at 0.1 s, 4 at 0.3 s, 3 at 0.6 s, 2 at 0.9 s, none at 1.3 s. 2.6.0
closes the same way.
**Goal:** opened again at any moment after a swipe-away, the app starts normally.

### What happens
- `MainActivity.onDestroy` ends the process inside the callback, so Android never hears that the activity is destroyed.
  One second after the removal it logs `Destroy timeout of remove-task, attempt to kill Task{...}` and kills the app by
  name: by then that is the new launch (`start not valid, killing pid=..., killedByAm=true`).
- Up to about 0.4 s after the removal the old process is still alive, and Android puts the new activity into it; the
  app's main starts a second time there and aborts (SIGABRT).

### Tried
- `super.onDestroy()` with tao's teardown (`destroy()`, `onActivityDestroy()`) taken out of the generated
  `WryActivity.kt`, and the kill posted to the main looper, so that Android is told first. Six tries each: none frozen
  at 0.9 s, 2 at 0.6 s, still all at 0 to 0.3 s, by the second cause. Not kept: it needs the second half too.

### Implementation
1. `packaging/android/MainActivity.kt`, `packaging/android/activity.py`: the change above, plus an activity that finds
   its process already used starts the app in a new process instead of creating tao again.
2. Check it on the oldest and the newest Android supported too: each version treats a removed task in its own way.

### Tests
- `tests/rendered_rust/test_rs_android_system.py`: the Recents case opens the app again at once, at several delays;
  then `REMOVED_TASK_TIMEOUT` goes.

### Docs
- `docs/user-guide.md` if it says anything about closing the app; `CHANGELOG.md` when committing.

### Done when
- [ ] 20 or more tries from 0 to 1.3 s each get a running app, with an empty crash log
- [ ] The app destroyed without being swiped away still reopens on its tab

---

## 61. The page's own colour before the web app appears

**Why:** on a first visit the browser shows a plain white page for about a second while the app downloads, in dark mode
too. Seen on 2026-12-23 in 2.7.0 and in 2.6.0 (the page is the same).
**Goal:** the page has the start screen's colour from its first moment, light or dark.

### Implementation
1. `packaging/web/build.py`: put `<meta name="color-scheme" content="light dark">` and a small inline style with the two
   start colours (`packaging/android/start_screen.py` holds them) into the page's head, before the preloads.

### Tests
- `packaging/tests/test_web_release.py`: the page's background before the app is drawn, in light and in dark.

### Done when
- [ ] No white frame on a first visit in dark mode, at 18 Mbit/s
