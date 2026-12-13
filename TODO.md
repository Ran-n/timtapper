<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 17:36:52.145973
+ Revised: 	2026/12/13 14:32:53.692325
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **5** | **0** |

Next item number: 46

## Index

- [24. Rust build: Windows, updater and CI](#24-rust-build-windows-updater-and-ci)
- [31. README, CONTRIBUTING and docs to the standard layouts](#31-readme-contributing-and-docs-to-the-standard-layouts)
- [43. Try the armeabi-v7a APK on a 32-bit phone](#43-try-the-armeabi-v7a-apk-on-a-32-bit-phone)
- [44. Refresh the bundled leaders and ship them](#44-refresh-the-bundled-leaders-and-ship-them)
- [45. Show which top the record is on track for while entering results](#45-show-which-top-the-record-is-on-track-for-while-entering-results)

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

## 24. Rust build: Windows, updater and CI

**Why:** the Python app ships `timtapper-<version>-windows-x64.zip` and a per-user
`timtapper-<version>-windows-x64-setup.exe` (Inno Setup, `scripts/timtapper.iss`) but has **no in-app updater**
(checked 2026-12-02: nothing in `src/` or `scripts/` asks a forge or checks a signature; `ui/leader_updates.py`
only refreshes the leader catalogue). So no copy in the field looks for any file name, and no bridge or old-name
files are needed. The Rust app needs the build matrix and updater of the global rules `feedback_build_matrix.md`
and `feedback_in_app_updater.md`. On 2026-12-02 the user decided the updater runs on Android too.
**Goal:** the Rust app ships a portable exe and an installer for Windows, updates itself on Windows and Android,
and CI builds, tests and drafts every release.

### Behaviour
- Assets `timtapper-<version>-windows-x86_64-portable.exe` (one file, installs nothing) and
  `timtapper-<version>-windows-x86_64-setup.exe`, each with `.b3` and `.minisig`. The installer is per user into
  `%LOCALAPPDATA%\Programs\Timtapper`, no elevation, the same binary renamed `timtapper.exe`, publisher Breren,
  Start menu entry, optional desktop shortcut (off by default), listed as plain `Timtapper`; it keeps
  `AppId={{C05E84E0-BC94-4C61-91D8-AFDD3726A92E}` from `scripts/timtapper.iss`, so it upgrades a Python install in
  place; uninstalling leaves the data.
- `timtapper --version` prints `Timtapper X.Y.Z`.
- Release builds get `TIMTAPPER_RELEASE_TARGET=<target>` (`windows-x86_64`, `android-arm64-v8a`, ...); a build
  without it is a build from source, never offers updates, and About says "built from source".
- The updater follows `feedback_in_app_updater.md` section by section: it asks GitHub and then GitLab for the
  latest published, non-pre-release release; downloads only an asset whose `.minisig` (minisign format, release
  public keys compiled in and printed in the README) and `.b3` both verify; never offers a downgrade. Windows:
  swaps the running exe and restarts; an installed copy corrects its installed-app record's version at the next
  start. Android: hands the verified APK to the package installer (`REQUEST_INSTALL_PACKAGES`, through the Android
  FileProvider). Web: no updater UI; the web release's service worker updates it (`packaging/web/sw.js`).
- **Settings › Updates**: check now, automatic daily check (on by default, remembered), the update banner, the
  wording of the rule; every refusal (bad signature, wrong hash, no network) shown, never swallowed; every string
  in en, es and gl.
- One function builds every asset name (`crates/platform/updater/src/asset.rs`); a tiny bin
  `timtapper-asset-name <target>` prints it for CI, so the names can't drift.
- Signing: `crates/tools/sign` (`timtapper-sign sign|verify`, minisign format). The key pair is made once; the
  secret key lives GPG-encrypted in `~/.release-keys/timtapper-release-signing.key.gpg` for unattended signing,
  with the backup in the user's KeePass (the rule's "Release key custody"). It never goes to CI or a forge.
- CI on the tag `vX.Y.Z`, on GitHub Actions and GitLab CI: fail when the tag and the workspace version differ; clippy
  on three targets, tests, the coverage gate (`packaging/rust_coverage.py lines`); build each target; pinned `b3sum`
  and `b3sum --check`; the installer test; build attestation; a draft release `Timtapper X.Y.Z` with that version's
  CHANGELOG section, failing on a missing section or a wrong file count. No Codeberg CI: delete
  `.forgejo/workflows/ci.yml` (global rule `feedback_push_all_remotes.md`: Codeberg's runners stop at 10 minutes).
- No build-machine path in any artifact: release builds pass `--remap-path-prefix` for the workspace, `CARGO_HOME`,
  `RUSTUP_HOME` and the home folder, and `release_env.scrub` overwrites the asset source paths Dioxus keeps
  (`packaging/release_env.py`, `docs/DEVELOPMENT.md` "No build-machine path in a release").

### Out of scope
- macOS and Linux: not supported targets (the spec lists Android, Windows and the web).
- Old-name copies (`windows-x64`): nothing in the field looks for them.

### Implementation
1. `crates/platform/updater`: the module split of the rule's section 1 (forge clients for GitHub and GitLab,
   download, verify, install per target), plus `asset.rs` and the `timtapper-asset-name` bin.
2. `crates/tools/sign`: `timtapper-sign`; make the key pair, put the public key in
   `crates/platform/updater/src/keys.rs` and the README.
3. `crates/ui/settings`: Settings › Updates and the banner, strings in every locale file.
4. `crates/platform/android`: the install hand-off and the manifest permission (`packaging/android/activity.py`).
5. `packaging/windows/build-installer.py` and `packaging/windows/test-installer.py` per the build matrix rule's
   "Installer rules"; the `.iss` adapted from `scripts/timtapper.iss` (same AppId).
6. `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.gitlab-ci.yml` for the Rust tree; delete
   `.forgejo/workflows/ci.yml`.
7. Release paths: the Windows build runs with `packaging/release_env.py`'s environment and `scrub`, and scans the
   portable exe and the installer's payload with its `scan` before signing.

### Tests
- Updater against a fixture release server: refuses a bad signature, a wrong hash, a missing `.minisig`, a
  downgrade and a pre-release; falls back to GitLab when GitHub fails; installs into a temp install and restarts;
  a source build offers nothing.
- `timtapper-asset-name` prints what `asset.rs` builds for every target; the README's public key equals
  `keys.rs`; `--version` prints `Timtapper <workspace version>`.
- The installer test script (refuses with a real install present, installs into a scratch folder, reinstall,
  uninstall leaves nothing) runs in CI.
- Rendered tests of Settings › Updates and the banner, light and dark.
- The portable exe and the installer pass `release_env.scan` (no home folder, no user name).

### Docs
- Branch `docs/DEVELOPMENT.md`: a "Releases" section (asset table, build and test installer commands, key
  handling, the numbered release steps of the rule); `README.md`: download table and the "Check that a download is
  genuine" block with the public key; the user guide: how updates work.

### Status (2026-12-11)
Built, tested and released in 2.0.0: the updater, Settings › Updates, `timtapper-sign`, the portable exe and the
installer (also over the Python 1.5.0 one), the end-to-end self-update on Windows and Android. The 2.0.0 files were
signed from the plain `~/.release-keys/timtapper-release-signing.key` (the user's choice on 2026-12-10). Open:
- **Key custody:** both key files are still plain in `~/.release-keys` and copied to the user's Desktop
  `claudeshareme` folder, waiting for the user to save them in KeePass; then the signing key is GPG-encrypted to the
  CONTRIBUTORS fingerprint, the BLAKE3 round trip checked, and both plain files and the Desktop copies shredded
  (`shred -u -z -n 3`). Nothing is deleted before the user says both are saved.
- **GitLab CI:** on the 2026-12-10/11 trial branch its `check` job and the `rust` job's coverage gate passed; the
  `windows` and `release` jobs never ran: the month's CI minutes ran out (`ci_quota_exceeded`), so the 2.0.0 GitLab
  release was made by hand. Rerun a trial (a `ci-trial` branch with its own rules) once the quota resets.
- **GitLab Pages:** `packaging/web/publish.py 2.0.0` pushed the 2.0.0 site to GitLab's `pages` branch on 2026-12-11,
  but its Pages job couldn't run (the same quota), so `ran-n.gitlab.io/timtapper` still serves 1.5.0. Once the quota
  resets, run the `pages` branch's pipeline (GitLab › Build › Pipelines › Run pipeline, branch `pages`) and check the
  page says `timtapper-version` 2.0.0.
GitHub's `ci` and `release` workflows passed on the trial branch and drafted the 2.0.0 release from its tag (the
build attestation failed twice on Sigstore's transparency log, a 500, and passed on the third run).

### Done when
- [ ] A tag drafts a release with every asset, `.b3` and `.minisig`, on GitHub (done for 2.0.0) and GitLab.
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

## 31. README, CONTRIBUTING and docs to the standard layouts

**Why:** the global rules `reference_readme_layout.md`, `reference_contributing_layout.md`. Done on `rust-rewrite`
(2026-12-08): the README in the rule's order with local badges (`assets/badges/`), light/dark screenshot SVGs
(`packaging/screenshots.py`, checked by `packaging/tests/test_screenshots.py`), CONTRIBUTING to its layout, the docs
renamed `docs/user-guide.md` and `docs/development.md` with links lines, Troubleshooting and Help, and every link
checked by `packaging/tests/test_docs_links.py`. One check needs the branch on the forges, which only a push gives.
**Goal:** the README is seen to render right on all three forges.

### Behaviour
- On GitHub, GitLab and Codeberg the branch's README shows its header, badges, gallery and footer, and each
  screenshot SVG shows the light capture in a light page and the dark one in a dark page.

### Implementation
1. After the next push of `rust-rewrite`, open the branch's README on each forge in a light and a dark browser
   theme; fix what differs (an SVG a forge refuses, a stripped attribute).

### Tests
- The two tests above stay green.

### Docs
- None of its own.

### Done when
- [ ] The README renders on GitHub, GitLab and Codeberg with the right image per colour scheme.

---

## 43. Try the armeabi-v7a APK on a 32-bit phone

**Why:** 2.0.0 ships `timtapper-<version>-armeabi-v7a.apk` for old 32-bit ARM phones (built through the patched
`vendor/manganis`, see `vendor/manganis/PATCHED.md`), marked untested in the release notes: the shared test phone
(`generic_phone_api34`, x86_64) translates only arm64 code, so no test ever ran it (2026-12-06; shipped untested by
the user's choice on 2026-12-10). The universal APK carries the same armeabi-v7a code.
**Goal:** the armeabi-v7a build is known to start, open an event and share, or its fault is found and fixed.

### Behaviour
- On a 32-bit ARM Android phone (or an armeabi-v7a emulator image) the APK installs, starts on the events list,
  opens an event and hands a share card to the share sheet.

### Out of scope
- The other ABIs: the rendered and upgrade tests cover x86_64, and arm64 is the same code as the phones in use.

### Implementation
1. Get a 32-bit ARM device: a real phone over adb, or a second AVD from an `armeabi-v7a` system image (the global
   rule allows a second phone only for another CPU, deleted when the test is done).
2. Install `dist/timtapper-<version>-armeabi-v7a.apk`, start it, open an event, tap Share result.
3. Fix whatever fails; if it can't be fixed, stop shipping the APK (asset list in `docs/development.md`,
   `packaging/android/build.py`, the README download table) and say so in the changelog.

### Tests
- The rendered suite's Android target on that device, if it can run there (`TIMTAPPER_AVD`, `ANDROID_SERIAL`).

### Docs
- `docs/development.md` (asset table) and the next release's notes: drop "untested".

### Done when
- [ ] The APK started, opened an event and shared on 32-bit ARM, or it no longer ships.

## 44. Refresh the bundled leaders and ship them

**Why:** 2.0.0 and 2.0.1 ship the leader list and portraits from 2026-10-19 (`assets/data/leaders.json`, `"generated"`),
because the pre-release refresh (`docs/development.md`, "Leader catalogue and portraits") was skipped for 2.0.0 and
failed for 2.0.1: on 2026-12-13 optcgapi.com didn't answer through Tor (`socks5h://127.0.0.1:9050`) over a dozen
fresh circuits for over an hour, while other sites did. The site itself was up: a copy of the app started by mistake without its proxy
reached it directly that day and found 7 new leaders (sets EB-05 and OP-18), so it refuses Tor exits rather than being
down. The tool fetches only through a `socks5h` proxy and the global
rule forbids the machine's own address, so 2.0.1 shipped without it (the user's choice). The app's daily leader check
asks the same site, so installs may not be getting new leaders either.
**Goal:** fresh installs start with every current leader and its portrait; the next release carries them.

### Behaviour
- `leaders.json` lists every leader optcgapi.com and Limitless TCG list on the day it runs; every new one has a
  portrait cropped at its face.

### Out of scope
- The app's own daily check: it already merges what the site answers; only check it isn't failing on its own.

### Implementation
1. Check optcgapi.com answers through Tor: `curl -x socks5h://127.0.0.1:9050 https://optcgapi.com/api/allSetCards/`
   (a fresh circuit each try: `socks5h://<random>:x@127.0.0.1:9050`). If it still doesn't, ask the user (another
   proxy, or wait); never fetch from the machine's own address.
2. `cargo run -p timtapper-leaders -- --proxy socks5h://127.0.0.1:9050`; for each "no placed face" warning, add the
   card to `crates/tools/leaders/data/portrait_crops.json` by eye and rerun with `--force`; look at every new portrait.
3. Start the app on scratch data and check the new leaders are in the picker.
4. Release it as the next patch (`/dbp`).

### Tests
- `cargo test -p timtapper-leaders -p timtapper-catalog`; the rendered suite's leader-picker baselines, re-reviewed if
  the list's first screen changed.

### Docs
- CHANGELOG: "Leaders up to <set>".

### Done when
- [ ] `leaders.json`'s `"generated"` is the run's date and the new leaders show in the app's picker.
- [ ] A release carrying them is published on every forge.

## 45. Show which top the record is on track for while entering results

**Why:** while adding rounds to an event, the event screen shows the record (e.g. 3-1) but not what it means in a
field of that size; the user wants to see, as they go, which top they're heading for (Top 64, Top 128 …), as asked
on 2026-12-13 ("live projection", their choice over picking a cut size by hand).
**Goal:** on an event with its number of players set, the event screen shows "On track for Top 64" (and the rank
range it stands for) under the record, updated as each Swiss round's result is entered.

### Behaviour
- Shown only when the event has `players` (`crates/model/events/src/event.rs`) and at least one Swiss round with a
  result; byes count as wins. Top-cut rounds and rounds without a result don't count.
- The projection: OPTCG has no draws, so after `r` counted Swiss rounds the expected number of players with exactly
  `k` wins is `players × C(r, k) / 2^r`. With `w` wins, the players ahead are those with more wins; the record stands
  for ranks `ahead + 1` to `ahead + same` (rounded to whole players, at least one). The line names the smallest
  bracket in `BRACKETS` (`crates/model/i18n/src/labels.rs`: 4, 8, 16 … 512) that holds the middle of that range:
  "On track for Top 64 · about #33–#58 of 300"; inside the top 2: "On track for the final"; past the largest
  bracket: "Outside the top 512".
- Once the event has a `placement`, the line is the placement's own label as today (the projection is no longer
  shown). A dropped event shows none.
- Every string in all three locales (en, es, gl).

### Out of scope
- Choosing the event's real top-cut size, and the wins still needed to make it (the "pick the cut" option the user
  didn't choose).
- Tiebreakers (opponents' win rates): the projection is by wins only, and says "about".

### Implementation
1. `crates/model/stats` (or `events`, beside `record.rs`): a pure `projection(players: u32, swiss: &[GameResult-ish
   per round]) -> Option<Projection { bracket: Option<u32>, from: u32, to: u32 }>` with the formula above; integer
   binomials in `u128` (r ≤ 20 is plenty; more Swiss rounds than that returns `None`).
2. A label function beside `placement_label` in `crates/model/i18n/src/labels.rs`.
3. The event screen (`crates/ui/event/src/header.rs`, under the record) renders it, updating when a result changes.
4. Translate the new strings (`crates/model/i18n/src/locales/{es,gl}.rs`).

### Tests
- Unit: known fields (8 players: 3-0 → Top 4 range #1–#1; 300 players after 4 rounds 3-1 → the ranks the formula
  gives), no players, no counted rounds, byes, top-cut rounds ignored, placement set, dropped.
- Property (proptest): the ranges of all records after `r` rounds tile `1..=players` in order.
- Screen render test in `crates/ui/event/tests`, and the rendered suite's event screen baselines on every target
  (light and dark), with the new line visible; re-review them.

### Docs
- README walk-through/FAQ line on the projection; user guide; CHANGELOG "Added".

### Done when
- [ ] Entering Swiss results on an event with players set shows and updates "On track for Top N · about #a–#b of P".
- [ ] All tests above pass on every target and the baselines are reviewed.
