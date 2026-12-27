<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 17:36:52.145973
+ Revised: 	2026/12/27 06:08:09.100094
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **3** | **1** |

Next item number: 63

## Index

- [25. Rust build: Windows, updater and CI](#25-rust-build-windows-updater-and-ci)
- [31. Check the TCG+ live follow-up at a real event](#31-check-the-tcg-live-follow-up-at-a-real-event)
- [62. Update installed Windows copies through the installer](#62-update-installed-windows-copies-through-the-installer)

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
- CI on the tag `vX.Y.Z`, on GitHub Actions (GitLab runs nothing since 2026-12-23: its free
  minutes kept running out; GitLab releases are made by hand from the signed GitHub files): fail when the tag and the workspace version differ; clippy
  on three targets, tests, the coverage gate (`packaging/rust_coverage.py lines`); build each target; pinned `b3sum`
  and `b3sum --check`; the installer test; build attestation; a draft release `Timtapper X.Y.Z` with that version's
  CHANGELOG section, failing on a missing section or a wrong file count.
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
  (`shred -u -z -n 3`). Nothing is deleted before the user says both are saved (asked on 2026-12-24: not yet).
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

### Status (2026-12-24)
- Step 3 is done for Swiss events: the events of 21 and 23 December stored on the user's phone match TCG+ (rounds, results,
  placements, standings). It turned up one fault, fixed: an event with no series title was stored as Other under the
  organiser's name.
- None of the user's bigger past events had a top cut, so its rounds can't be checked from the past.
- Left: step 2 at the next event (the live pairing, `event_result` mid-event, one table kept per round), and a top cut
  when the user plays one. A release keeps its log in its private folder, out of adb's reach, and `logcat` holds hours at
  most, so connect the phone that ran the event the same day. The backup can't be saved to the phone's storage from the
  share menu (it offers only people, mail and cloud apps): read the event off the app's screens with `uiautomator dump`.
- Set up on 2026-12-26, updated to 2.10.0 on 2026-12-27: the released app (arm64-v8a) is installed on the test phone that stays plugged into the PC, for
  the user to sign in to TCG+ there and say when the next event starts. It is a real, signed-in copy: never uninstall,
  clear or replace it with a test build.
- How to follow it: within the hour before round 1, open Timtapper, so it finds the event and starts its service; after that it goes
  on with the screen off. A release does write its log to `logcat`, seen on 2026-12-26
  (tag `RustStdoutStderr`), so stream it to a file on the PC from the start, because the phone's buffer is small:
  `adb -s <serial> logcat -s RustStdoutStderr:V`. The log has no answer bodies: read the table, opponent and standings
  off the screens with `uiautomator dump`.

### Tests
- A regression test per finding, from the anonymised recorded answer.

### Docs
- docs/development.md "Importing TCG+ events": move each checked item from "Still unverified" to "Checked live".

### Done when
- [ ] A live event was followed to its end and every unverified item is checked or fixed.

---

## 62. Update installed Windows copies through the installer

**Why:** the in-app updater replaces only `timtapper.exe`, in an installed copy too, and corrects the version in Windows'
list of apps. Anything else a release changes (a shortcut's name or icon, `timtapper.ico`, the uninstaller, the record's
other values) stays as the first install wrote it. An update must leave an installed copy as a fresh install would.
**Goal:** a copy put there by the installer, for one user or for all, updates by running the new release's installer
without a window, and comes back as it was. A portable copy goes on swapping its program.

### Behaviour
- A copy counts as installed when the installer's record (this user's, else all users') names the folder the running
  program is in, compared without case and without a trailing separator. Any other copy is portable.
- An installed copy is offered `timtapper-<version>-windows-x86_64-setup.exe`, with the same signature and hash checks
  as the portable file, before and after the download, and again right before it runs.
- For one user: when the app closes to restart, the setup runs with `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER`,
  `/DIR` with the copy's folder and `/LOG`; it waits for the app to close (at most a minute, else it changes nothing)
  and opens it again.
- For all users: the administrator helper (`install/elevated.rs`) is asked for while the app is still open, so a "no"
  leaves it running. It reads the setup once into memory, checks it, writes it in the program's folder and runs it from
  there with `/ALLUSERS`. Its log, report and copy stay in the program's folder: nothing an administrator writes goes in
  the download folder, which any program of the person's can turn into a link.
- When the setup ran as an account other than the session's, it doesn't open the app, which would open as theirs.
- A setup that stopped midway leaves a note; the next start says so in the banner, with the log's path and the release page.
- The first release with this is still reached by a swap: at its first start, an installed copy runs its own version's
  setup once, and a file records the version tried so that a failing setup isn't run at every start.
- Never in the driven test build, except in the test made for it.

### Out of scope
- Android and the web, and the portable copy's swap.

### Implementation
1. `crates/platform/updater/src/registration.rs`: tell whether the running copy is installed, and for whom, from the records.
2. `crates/platform/updater/src/target.rs`: choose `Asset::WindowsSetup` for an installed copy, `WindowsPortable` otherwise.
3. `crates/platform/updater/src/install/`: a `setup.rs` that checks the kept setup again and runs it with the switches
   above, and the note it leaves; `elevated.rs` takes the setup as well as the portable file, each only for its own route.
4. `crates/app/timtapper/src/updates/place.rs`: choose the route; `work.rs`: run the per-user setup at the close.
5. `packaging/windows/timtapper.iss`: a `/NOTE=<file>` switch whose file is deleted only when the setup finishes, waiting
   for the closing copy, and opening the app again after a silent update unless it runs as another account.
6. The banner's line for a setup that stopped midway, in every locale (`crates/model/i18n/src/locales/`).

### Tests
- `crates/platform/updater/tests/`: which copies count as installed; a setup with a wrong hash, key, name or version is
  refused and never run; the elevated route writes nothing outside the program's folder.
- `packaging/tests/test_self_update.py` and `test_self_update_all_users.py`: an installed copy, per user and for all,
  updates through its setup: a renamed shortcut and a changed icon arrive, the record says the new version, one record
  only, the app opens again, no note is left. A copy that doesn't close is left alone with the note.
- `packaging/windows/test-installer.py`: the `/NOTE` file is deleted at the end and kept after a stop.

### Docs
- `docs/development.md`, the updater's section; `docs/user-guide.md`, "Updates"; the spec's line on the updater. Changelog:
  "Updating an installed copy on Windows runs the new version's installer, so its shortcuts, icon and uninstaller are renewed too."

### Done when
- [ ] Both installed modes update from the last release on a real installed copy, with one record and renewed shortcuts.
- [ ] A portable copy still updates by the swap.
- [ ] Every test above passes, and the rendered suites are clean in every language.
