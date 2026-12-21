<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 17:36:52.145973
+ Revised: 	2026/12/21 09:00:56.221242
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **9** | **2** |

Next item number: 53

## Index

- [24. Rust build: Windows, updater and CI](#24-rust-build-windows-updater-and-ci)
- [31. README, CONTRIBUTING and docs to the standard layouts](#31-readme-contributing-and-docs-to-the-standard-layouts)
- [46. Link Bandai TCG+: fill in events, pairings and standings](#46-link-bandai-tcg-fill-in-events-pairings-and-standings)
- [47. Register the app with Google's Android developer verification](#47-register-the-app-with-googles-android-developer-verification)
- [48. Database constraints the code relies on](#48-database-constraints-the-code-relies-on)
- [49. Build the Android app in CI](#49-build-the-android-app-in-ci)
- [50. Updater: try the other forge when a signature fails](#50-updater-try-the-other-forge-when-a-signature-fails)
- [51. New leaders added by a daily job](#51-new-leaders-added-by-a-daily-job)
- [52. Run the all-users update test](#52-run-the-all-users-update-test)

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
- **GitLab CI:** slimmed on 2026-12-14 to the Linux `check` job (the free minutes ran out, `ci_quota_exceeded`);
  GitLab releases are made by hand (`docs/development.md`, "Releases").
- **GitLab Pages:** `packaging/web/publish.py` pushes each release's site to the `pages` branch; a monthly pipeline
  schedule (the 1st, 06:00 UTC) deploys it, so GitLab's copy of the site can lag the other hosts by up to a month.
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

## 31. README, CONTRIBUTING and docs to the standard layouts

**Why:** the user's standard layouts for a README and a CONTRIBUTING. Done on `rust-rewrite`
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

## 46. Link Bandai TCG+: fill in events, pairings and standings

**Why:** on 2026-12-13 the user asked whether Timtapper could connect to Bandai TCG+ (the official app: member ID,
event entry, pairings, rankings), fill in the event and say when a round or the event ends. Bandai publishes no
API. Another app of the user's already talks to the TCG+ *website's* API
(`https://api.bandai-tcg-plus.com/api`) with the user's sign-in token, captured by a sign-in window on
`https://www.bandai-tcg-plus.com/`, so that route is the one to follow.
**Goal:** with a TCG+ sign-in, an event can be created from a TCG+ event the user entered (name, date, type, store,
players), its rounds filled from TCG+'s pairings and results, and the app tells the user when the next round is
paired and when the event has ended.

**Decided with the user (2026-12-13):** an event companion on Windows and Android (the web likely can't call
the API from another site): **read first** (pairing, standings, history, the event filled in), **writes later**
(reporting and confirming results, as a second step once the reads have proved reliable at real events); TCG+
calls go **through Tor first** (`socks5h://127.0.0.1:9050`), and if Bandai refuses Tor, ask the user before any
other route.

### Behaviour
- Settings › Bandai TCG+: sign in (a sign-in window), shows the player name, sign out. The token
  is kept like other secrets of the platform (never in logs; the backup leaves it out).
- On an event linked to a TCG+ event: "Refresh from TCG+" fills rounds (opponent's name in the round notes; the
  opponent's leader stays the user's to pick, TCG+ doesn't know it), results, the player count and the final
  placement.
- Notifications ("Round 3 is paired", "The event has ended: you finished #5") while the app runs, if TCG+ exposes
  pairings; otherwise none.

### Out of scope
- Entering events on TCG+ (the user's other app does it).
- Any route other than the website's own calls with the user's own sign-in.

### Implementation
1. Discovery. Done from the site's own script on 2026-12-13 (fetched through Tor; no sign-in): the website
   (`https://www.bandai-tcg-plus.com/dist/js/bundle.js`, API base in `/js/api_url.js`) calls, all under
   `https://api.bandai-tcg-plus.com/api/user/`:
   - `event/{eventId}/history` → `user`, `event`, `rounds`: the player's rounds in an event;
   - `event/{eventId}/standing` → `event.rankings`: the standings;
   - `pairing/{eventId}` → `match` (`id`, `round`, `point`, `has_result`), `event`, the opponent; byes and losses
     are names marked `BYE@@@` / `LOSS@@@`;
   - `ranking/event_result/{eventId}` → `event`, `rankings`: the final results;
   - `my/event` (`selected_tab` picks the list) → the player's events;
   - `POST match/{matchId}/result` (form: win, lose and draw counts, `both_lose`, `lang`) and
     `PUT match/{matchId}/result/confirm`: how players report and confirm a result on TCG+.
   Still to see with the user signed in (a past event is enough): each answer's exact fields. Only the live
   behaviour (how a new pairing shows up) needs a real event.
2. Route every TCG+ call through Tor (decided above); if Bandai refuses it, stop and ask the user.
3. The existing `crates/platform/tcg_plus` crate (native and web where possible), put behind a model trait as the
   leader fetch is.
4. Settings section, event screen button, notifications (Android notification, Windows toast).

### Tests
- Parsers against recorded (anonymised) responses; refusal and expiry paths; the token never logged.
- Rendered: sign-in state, the refresh filling rounds (against a local fake TCG+ server).

### Docs
- README feature line and Privacy section (what goes to Bandai), user guide section, development docs.

### Done when
- [ ] Discovery done and reported to the user, and they chose to go on.
- [ ] Signed in, an event is filled from TCG+, on every target the API allows.

## 47. Register the app with Google's Android developer verification

**Why:** the user saw Play Protect's "may be harmful" / scan prompts installing the APK (2026-12-13). The APK asks
only `INTERNET` and `REQUEST_INSTALL_PACKAGES`, none of the permissions that make Play Protect block an install
(https://developers.google.com/android/play-protect/warning-dev-guidance); the prompts are the "unknown app" ones,
which appeals don't remove. The target SDK part is done (API 36 since 2.2.0, `packaging/android/sdk_level.py`).
Google's Android developer verification (Play Console › Android developer verification; register the package name
with the signing key's certificate, https://support.google.com/googleplay/android-developer/answer/16761053) ties
sideloaded apps to a verified developer.
**Goal:** the user decides whether to register `com.breren.timtapper`; if yes, it is registered under their verified
identity.

### Implementation
1. Ask the user (it needs their Play Console account and identity).
2. If yes: give them the release signing certificate's SHA-256 (`apksigner verify --print-certs` on a release APK)
   and walk them through registering the package name.

### Done when
- [ ] The user decided, and if yes the package is registered.

## 48. Database constraints the code relies on

**Why:** the 2.4.0 sweep (2026-12-15) found rules only the code enforces in `crates/platform/storage/src/schema.sql`
(revision 0006, the Python app's, pinned to `crates/platform/storage/tests/fixtures/python-0006.db` by `python_database.rs`): `event.date`
has no shape check, though screens sort it as text; `card_set.code` and `leader.code` are `VARCHAR(16|24)`, which
SQLite doesn't enforce (a backup's codes are capped since 2.4.0, `crates/model/backup/src/fields.rs`, and the
catalogue's from optcgapi too); `event.name`'s 120 characters and an event's 64 rounds (`crates/model/events/src/
limits.rs`, `crates/platform/storage/src/write_round.rs`) are checked only in code; `game.went_first`, `chose_turn`
and `dropped` have no `IN (0, 1)`; nothing ties a match's `game` rows to its `best_of`. They weren't added in 2.4.0
because the schema is shared at 0006 with the Python app's database and changing it needs a migration.
**Goal:** the database refuses what the code assumes can't happen.

### Implementation
1. Add revision 0007: `SCHEMA_REVISION` and `schema.sql` in `crates/platform/storage/src/store.rs`, and a migration
   step from 0006 in `SqliteStore::checked` (copy each table into one with the CHECKs, in one transaction): `event.date`
   `GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'`, `length(code) <= 16|24`, `length(name) <= 120`, the three `IN (0, 1)`.
2. A trigger refusing a 65th `match` row of an event (`ROUNDS_MAX`), beside the code's check; a backup's own bound
   (`BACKUP_ROUNDS_MAX`, 1000) stays above it so older databases with more rounds still restore: decide whether the
   trigger applies to restores (it mustn't refuse a backup the app wrote).
3. A trigger (or the write paths in `crates/platform/storage/src/write_round.rs` only, documented) for games beyond `best_of`.
4. A database at 0007 opened by 2.3.x reads as `Newer`, which already offers the update: check the message.

### Done when
- [ ] A 0006 database (the fixture) migrates to 0007 keeping every row; tests for each new CHECK refusing.
- [ ] An older app meeting 0007 shows the newer-data message and offers the update.

## 49. Build the Android app in CI

**Why:** `packaging/android/MainActivity.kt` and `UpdateInstaller.kt` are compiled only by the maintainer's
`packaging/android/build.py`: a Kotlin mistake surfaces at release time, and 2.3.0 shipped a release-only Android
setting that blanked the app (fixed in 2.3.1) because no automated run used a release-configured APK. The upload
key never goes to CI, so CI can build only an unsigned or debug-signed APK.
**Goal:** every push to main builds the Android app in release configuration (unsigned) on GitHub Actions and starts
it on an emulator to check its first screen draws.

### Implementation
1. A `android` job in `.github/workflows/ci.yml` on `ubuntu-latest`: the NDK and SDK (android-actions/setup-android,
   pinned to a commit), dx 0.7.10, then `packaging/android/build.py --unsigned` with a throwaway key made in the job
   (`keytool -genkeypair`), never the real one.
2. reactivecircus/android-emulator-runner (pinned) with API 34, installing the x86_64 APK and checking the first
   frame isn't only the window background (as `packaging/tests/test_android_upgrade.py` reads the screen).
3. Keep the job's run time in mind: public repositories have free minutes on GitHub, the user's rule is free compute
   only.

### Done when
- [ ] A push builds the APK and the emulator check passes; a broken Kotlin file or a blank first screen fails it.

## 50. Updater: try the other forge when a signature fails

**Why:** found by the 2026-12-20 review. The updater asks GitHub and GitLab, takes the newest version offered and
checks its signature only when it downloads (`proof` in `crates/platform/updater/src/download.rs`). If one forge
offers a newer version whose `.b3` and `.minisig` don't verify (a broken upload, or a forge taken over), the update
fails with the signature error and the other forge's good release is never tried. Nothing unsigned is ever installed:
people are only kept from updating until the bad release is gone.
**Goal:** a release that doesn't verify is skipped, and the best one that does is offered and installed.

### Implementation
1. `crates/platform/updater/src/check.rs`: `check` returns every offer newer than this copy, newest first, instead of
   one (`Status::Available(Box<Offer>)` becomes a list). Same version from both forges: both stay, in the forges' order.
2. `crates/app/timtapper/src/updates/work.rs` and `updates.rs`: on `UpdateError::Signature` or a wrong hash, log it
   and try the next offer; the banner names the version that is really being installed.
3. Every offer still goes through `proof`: the trusted comment, the signature and the hash, and it must be newer than
   this copy. Only when no offer verifies is the signature error shown.

### Done when
- [ ] A test with a forged newer release on one forge and a good one on the other installs the good one, and one with
  only the forged release shows the signature error and installs nothing.
- [ ] The elevated helper's path is covered by the same two tests.

## 51. New leaders added by a daily job

**Why:** optcgapi.com can lag a release by days (ST37 and ST38, out on 2026-12-18, weren't there two days later), while
Bandai's English card list had them. Since 2.4.0 the app also reads timtapper's own list,
`crates/tools/leaders/data/official_leaders.json`, from GitHub's main branch, but somebody has to add each leader by
hand. The app must not read Bandai's page itself: it is a web page, whose redesign would break every install.
**Goal:** a leader on Bandai's list reaches the app within a day, with nobody doing anything but checking it.

### Implementation
1. `timtapper-leaders official`: reads the set list and each newest set's page
   (`https://en.onepiece-cardgame.com/cardlist/?series=5690NN`, NN the starter deck; the `<option>`s give every id) and
   takes each `<dl class="modalCol">` whose line says LEADER: code, name, colours. Parallels (`_p1`) are skipped. A
   page it can't read is an error, never an empty list.
2. It writes those the card API lacks into `official_leaders.json`, takes out the ones it has now, and makes each
   portrait with the default crop.
3. A daily GitHub Actions job runs it and opens a pull request with the portraits shown, so a person checks the faces
   (`portrait_crops.json`) before they go out. From a developer's machine it still runs only through the proxy.

### Done when
- [ ] Tests read saved copies of the pages (a starter deck, a booster, one with no leader, a broken one).
- [ ] The job has opened a pull request for a set the card API lacked, or a dry run shows what it would open.
- [ ] `docs/development.md` ("Leader catalogue and portraits") says the job does it.

## 52. Run the all-users update test

**Why:** 2.4.0 shipped without `packaging/tests/test_self_update_all_users.py` (marker `windows_admin`) having run on
it: it needs a person at the PC to answer three Windows UAC prompts, and the user wasn't there (2026-12-20). It is the
only check of the in-app updater on an install in Program Files (the elevated helper, `elevated.rs`, swapping the
program and correcting the all-users record). The other release checks passed on 2.4.0.
**Goal:** the test has run and passed on the current code, before the next release at the latest. Do it whenever the
user says they are at the PC, whatever else is above it.

### Behaviour
- Windows asks three times: the test's own install, the update (the step under test), the uninstall. Each needs Yes.

### Out of scope
- Changing the test, unless it fails.

### Implementation
1. Ask the user (AskUserQuestion) to be at the PC for about 10 minutes and to answer Yes to three Windows prompts.
2. Run `uv run pytest packaging/tests/test_self_update_all_users.py -m windows_admin` (docs/development.md, "Testing").
3. On a failure: find the cause, fix it with a test, and release the fix as a patch version.
4. Afterwards, check `C:\Program Files\Timtapper-update-test` is gone and no `timtapper.exe` is left running.

### Tests
- The test itself; nothing new unless it finds a bug.

### Docs
- None, unless a fix changes the updater. Changelog: only for a fix.

### Done when
- [ ] The test passed on the current main, with the pytest summary line quoted in the hand-over.
- [ ] No test install or process is left behind.
