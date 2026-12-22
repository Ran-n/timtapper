<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 17:36:52.145973
+ Revised: 	2026/12/22 16:24:01.230253
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **33** | **2** |

Next item number: 57

## Index

- [24. Make the Android rendered tests reliably green](#24-make-the-android-rendered-tests-reliably-green)
- [25. Rust build: Windows, updater and CI](#25-rust-build-windows-updater-and-ci)
- [26. README, CONTRIBUTING and docs to the standard layouts](#26-readme-contributing-and-docs-to-the-standard-layouts)
- [27. Register the app with Google's Android developer verification](#27-register-the-app-with-googles-android-developer-verification)
- [28. Build the Android app in CI](#28-build-the-android-app-in-ci)
- [29. Updater: try the other forge when a signature fails](#29-updater-try-the-other-forge-when-a-signature-fails)
- [30. New leaders added by a daily job](#30-new-leaders-added-by-a-daily-job)
- [31. Check the TCG+ live follow-up at a real event](#31-check-the-tcg-live-follow-up-at-a-real-event)
- [32. Make the TCG+ sign-in quicker and clearer](#32-make-the-tcg-sign-in-quicker-and-clearer)
- [33. A compact TCG+ account card, and the player's name on the main screen](#33-a-compact-tcg-account-card-and-the-players-name-on-the-main-screen)
- [34. TCG+: a single import never waits behind the list or an import-all run](#34-tcg-a-single-import-never-waits-behind-the-list-or-an-import-all-run)
- [35. From TCG+ opens at once: the list is kept, shown page by page and refreshed behind it](#35-from-tcg-opens-at-once-the-list-is-kept-shown-page-by-page-and-refreshed-behind-it)
- [36. Imported TCG+ events get their set from the date](#36-imported-tcg-events-get-their-set-from-the-date)
- [37. Format stages: OP18.1 after a structure deck](#37-format-stages-op181-after-a-structure-deck)
- [38. The leader picker's search starts empty after a pick](#38-the-leader-pickers-search-starts-empty-after-a-pick)
- [39. Finished events: closed to new rounds, with Finish and Reopen](#39-finished-events-closed-to-new-rounds-with-finish-and-reopen)
- [40. Imported TCG+ events close themselves when TCG+ says they're over](#40-imported-tcg-events-close-themselves-when-tcg-says-theyre-over)
- [41. The TCG+ tag sits on each value and stays when you add dice](#41-the-tcg-tag-sits-on-each-value-and-stays-when-you-add-dice)
- [42. A Store field for events, filled from TCG+ instead of the notes](#42-a-store-field-for-events-filled-from-tcg-instead-of-the-notes)
- [43. Standings show the players' names](#43-standings-show-the-players-names)
- [44. A round icon-only New event button that never hides the last card](#44-a-round-icon-only-new-event-button-that-never-hides-the-last-card)
- [45. The opponent's name leads an imported round; the table is a small detail](#45-the-opponents-name-leads-an-imported-round-the-table-is-a-small-detail)
- [46. Stats by opponent: your record against each person](#46-stats-by-opponent-your-record-against-each-person)
- [47. An opponent's name on rounds you add by hand](#47-an-opponents-name-on-rounds-you-add-by-hand)
- [48. Importing a TCG+ event you already added by hand asks to merge them](#48-importing-a-tcg-event-you-already-added-by-hand-asks-to-merge-them)
- [49. Merge duplicates already made, and Import all asks about likely ones](#49-merge-duplicates-already-made-and-import-all-asks-about-likely-ones)
- [50. The leader filter opens the leader picker](#50-the-leader-filter-opens-the-leader-picker)
- [51. Themed dropdowns everywhere instead of the system's lists](#51-themed-dropdowns-everywhere-instead-of-the-systems-lists)
- [52. Today's TCG+ events are imported and followed by themselves](#52-todays-tcg-events-are-imported-and-followed-by-themselves)
- [53. Short, specific names for imported events](#53-short-specific-names-for-imported-events)
- [54. The leader's card code on the Events list cards](#54-the-leaders-card-code-on-the-events-list-cards)
- [55. Upcoming TCG+ events near your stores](#55-upcoming-tcg-events-near-your-stores)
- [56. Enter and withdraw TCG+ events from Timtapper](#56-enter-and-withdraw-tcg-events-from-timtapper)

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

## 24. Make the Android rendered tests reliably green

**Why:** 2.6.0 was released on 2026-12-22 with the Android rendered suite not fully green (the user chose to release:
Windows and web all green, 334 passed; Rust tests and clippy clean). Two fresh-boot runs of `-m rust_android` on the
released code each passed 188 and failed 2, different tests each time:
- `test_the_first_followed_running_event_asks_for_the_permission[android]`: `assert 0 == 1` on `permission_asks`;
- `test_androids_back_key_closes_a_question_or_the_picker_and_stays[android-leader-picker]`: the sheet stays open
  after back, and the app log shows no back handling;
- `test_a_refused_download_says_why_and_where_to_get_it[android-light]` (`banner-refused-light`, 73 px on the "+") and
  `test_screen_matches_baseline_and_reads_clearly[android-events-light]` (73 px, on the event-list thumbnails);
- once, earlier: a tag count of 15 against 14.
- on GitHub's runner, once (2.6.0's first release run): `packaging/tests/test_web_release.py::test_a_repeat_visit_is_no_slower_than_the_first`
  timed out after 30 s waiting for the service worker to control the page (`controlled`); locally it passes in 0.2 s.
  Find what delays the worker there (its install caches the whole build) and wait on the worker's own `activated`
  state, not a fixed 30 s.
What was already found and fixed is in `docs/development.md` (the Android driver paragraph: WebView size rounding,
`-gpu swiftshader_indirect`, waiting for the page target, animation waits, hover only under `@media (hover: hover)`).
Software rendering reduced the pixel differences between boots but did not remove them.
**Goal:** two runs of `-m rust_android`, each after a fresh emulator boot, pass with 0 failures.

### Implementation
1. Permission test: log when the app asks (Kotlin `LiveNotifier.kt` and `crates/ui/tcg_plus/src/live.rs`) and when
   the test reads `permission_asks`; find whether the ask is never made or the count is read too early; fix the cause.
2. Back key: check whether the key reaches the WebView while the sheet is opening (`adb shell input keyevent 4`
   against the activity's back callback); wait for the app to report the sheet open, not for animations.
3. The 73 px differences: diff the images of failing runs against the baseline; if they are anti-aliasing at
   fractional pixels, put the "+" and the thumbnails on whole device pixels in the CSS, or mask only those spots with a
   written reason. Never raise the global tolerance.
4. `tests/rendered_rust/android_phone.py` is 428 lines: split adb and screen capture into their own modules.

### Done when
- [ ] Two fresh-boot Android runs with 0 failures, and the Windows and web runs still green.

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

## 26. README, CONTRIBUTING and docs to the standard layouts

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

### Implementation
1. Ask the user (it needs their Play Console account and identity).
2. If yes: give them the release signing certificate's SHA-256 (`apksigner verify --print-certs` on a release APK)
   and walk them through registering the package name.

### Done when
- [ ] The user decided, and if yes the package is registered.

## 28. Build the Android app in CI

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

## 29. Updater: try the other forge when a signature fails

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

## 30. New leaders added by a daily job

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

## 32. Make the TCG+ sign-in quicker and clearer

**Why:** the user, 2026-12-22: "check if the log in process on the app can be made easier for the user cuz rn it only
just loads a browser". Today Settings › Bandai TCG+ › "Sign in to Bandai TCG+" opens a bare window on TCG+'s front
page (`TCG_PLUS_URL = "https://www.bandai-tcg-plus.com/"` in `crates/platform/tcg_plus_session/src/request.rs`):
Windows a `tao`/`wry` child window (`tcg-plus-sign-in`), Android a full-screen dialog
(`packaging/android/TcgPlusSignIn.kt`). Nothing tells the person what to do in it. They must find TCG+'s own login
button, go through the Bandai Namco ID pages, and trust that the window closes by itself. That happens once the page
stores `localStorage.userToken` (polled every second, see "Sign-in and the token's store" in `docs/development.md`).
The WebView profile is wiped before and after each sign-in, so nothing is remembered: no saved e-mail, no autofill.
**Goal:** one tap in Settings lands the person straight on the TCG+/Bandai Namco ID login form. The app says in one
line what will happen ("Sign in with your Bandai Namco ID; this window closes by itself"), the e-mail is pre-filled the
next time, and the app asks them to sign in again as rarely as TCG+ allows.

### Behaviour
- The sign-in window opens on the login page itself, not on TCG+'s front page. If TCG+ is already signed in there
  (impossible today, since the profile is wiped), the token is read at once and the window closes.
- The window shows a short header line in the app's language: what to do and that it closes by itself. On Windows
  this goes in the window title (the child window has no app chrome); on Android, in the dialog's existing header
  under the title.
- If the person picks a sign-in option that refuses embedded browsers (Google answers `disallowed_useragent` to
  WebViews), the app says so in words. It names the way that works (the Bandai Namco ID e-mail and password) and never
  shows a blank or error page with no explanation.
- The e-mail address can be remembered: after a successful sign-in, Settings › Bandai TCG+ offers "Remember my e-mail
  on this device" (off by default; the person's choice, persisted like every setting). When it is on, the next sign-in
  fills the login form's e-mail field. The password is never stored by the app.
- An expired session renews itself without asking (already: `Importer::renew` calls `register/refresh_token` on
  `SignedOut`). The person is asked to sign in again only when the refresh fails too, with the reason in words.
- Every new string in en, es and gl.

### Out of scope
- A native e-mail/password form in the app that posts to Bandai's login: the app would handle the person's Bandai
  password and copy a login flow Bandai can change at any time. The official page in a WebView keeps the password on
  Bandai's side.
- Opening the system browser instead of the WebView: the app couldn't read the token back from it.
- Keeping the whole WebView profile between sign-ins: wiping it is deliberate, so the session lives only in the token
  vault (Credential Manager / Android Keystore).

### Implementation
1. Find the login route: read TCG+'s own script (`https://www.bandai-tcg-plus.com/dist/js/bundle.js`, the one the
   API calls come from, see "Importing TCG+ events" in `docs/development.md`) for the path its login button opens. It
   is either a TCG+ page or a Bandai Namco ID authorize URL with its own query. TCG+ refuses Tor exits, so read it
   from the developer's own connection like the earlier TCG+ research (dev tooling, one request). Note the exact URL and
   its date in `docs/development.md`.
2. `crates/platform/tcg_plus_session/src/request.rs`: add `TCG_PLUS_SIGN_IN_URL` with that route and open it instead
   of `TCG_PLUS_URL`. Keep `TCG_PLUS_HOST` as the host the token is read on. If the login runs on another host (Bandai
   Namco ID), the token poll must still wait for the redirect back to `www.bandai-tcg-plus.com` before it reads
   `localStorage` (`page.rs` already checks the host). If the route ever answers 404, fall back to the front page and
   log a warning, never a dead window.
3. The help line: a new string ("Sign in with your Bandai Namco ID. This window closes by itself.") in
   `crates/model/i18n/src/locales/{en,es,gl}.rs`, sorted by key in byte order. Windows: pass it as part of `title`
   (`window_title(tr)`). Android: a second `TextView` under the header's title in `TcgPlusSignIn.kt`, passed through the
   config JSON (`request.rs`'s config and the Kotlin parser).
4. Refused embedded login: in the Windows child (`win/` navigation log) and `TcgPlusSignIn.kt`
   (`WebViewClient.shouldOverrideUrlLoading` / `onReceivedError`), detect a navigation to `accounts.google.com` (and
   Apple's `appleid.apple.com` if Bandai offers it). Answer a new outcome `embedded_refused` in the JSON line
   (`answer.rs`) and add `SignInError::EmbeddedRefused`, whose `text(tr)` explains it in the three languages.
5. Remembered e-mail: a setting `tcg_plus_remember_email` (prefs crate, off by default). After a token arrives, the
   page script reads the login form's e-mail field value it last saw (kept by an `input` listener the window
   injects on the login page) and returns it with the token. It is saved in the token vault under its own name
   (`TokenVault::named("tcg_plus_email")`), never in plain settings. On the next sign-in it is filled into the field
   by an injected script. Turning the setting off forgets it at once. "Sign out" forgets both.
6. Logging: the outcome and which route opened, never the e-mail or the token (`timtapper::tcg_plus::sign_in`).

### Tests
- `request.rs` unit: the production site opens the login route and reads the token on `TCG_PLUS_HOST`.
- `page.rs` unit: the token script waits for the TCG+ host after a redirect from another host; the e-mail fill script
  fills only an e-mail field on the login host.
- `answer.rs` unit: `embedded_refused` parses; its text exists in en, es, gl.
- Windows integration (`tests/session`, test host): a local "login page" on another port that redirects back to the
  token page signs in, and the remembered e-mail is filled on the second run; a navigation to a fake
  `accounts.google.com` host answers `EmbeddedRefused`.
- Vault: the e-mail round trip under its own name, and "Sign out" leaves neither entry (Credential Manager test name).
- Rendered (`tests/rendered_rust/test_rs_tcg_plus.py`, Windows, web and Android, light and dark): Settings shows the
  remember-e-mail switch after a sign-in; the refused-login message shows in words.
- i18n completeness test covers the new keys.

### Docs
- `docs/user-guide.md` "Bandai TCG+": the window opens on the login, closes by itself, the remember-e-mail switch, and
  "use your Bandai Namco ID e-mail and password; Google sign-in doesn't work inside apps".
- `docs/development.md` "Sign-in and the token's store": the login route and its date, the fallback, the e-mail
  vault entry, the new outcome.
- `PRIVACY.md`: the e-mail is kept only when the person turns it on, in the system's protected store.
- Changelog: "The TCG+ sign-in opens straight on the login, says what to do, and can remember your e-mail".

### Done when
- [ ] On Windows and Android a sign-in starts on the login form, and the window closes by itself after it.
- [ ] Choosing Google shows the explanation, not a blank page.
- [ ] With the switch on, the second sign-in has the e-mail filled; off, it is forgotten.
- [ ] All tests above pass; en, es, gl complete.

## 33. A compact TCG+ account card, and the player's name on the main screen

**Why:** the user, 2026-12-22: "the logged in view in settings is way to antiuser and so much text and i cant even see
the person username anywhere on the main app". Today Settings › Bandai TCG+ signed in
(`crates/ui/tcg_plus/src/section.rs`, `SignedIn` and `AccountLines`; baseline
`tests/rendered_rust/baselines/windows/tcg-plus-settings-in-light.png`) is six paragraphs of the same body text
stacked down the page:
- an intro ("Bandai TCG+ shows your events, pairings and standings. Timtapper signs in to it in a window and only reads
  from it.");
- "Signed in as Player A" and "Member number 0000000001" as plain lines;
- a four-line explanation of live notices;
- two equal tonal buttons, "Turn live notices off" and "Sign out";
- "Events you imported stay on this device after you sign out.";
- "Your TCG+ sign-in stays on this device; Timtapper only reads your events from TCG+."

The name is lost in the text, and nothing outside Settings says who is signed in. The Events screen only gains a
"From TCG+" tonal button (`crates/ui/tcg_plus/src/entry.rs`, `TcgPlusEntry`, placed above the list by `Events` in
`crates/ui/workspace/src/routes.rs`).
**Goal:** signed in, Settings shows one small account card: the name big, the member number small, a live-notices
switch and a quiet "Sign out". The explanations shrink to one muted line. On the Events screen the big "From
TCG+" button becomes a small image-only button in the top bar showing the player's initial.

### Behaviour
- **Settings, signed in:** a `card` with:
  - a round initial badge (the name's first letter, `--primary-container` background, 40 px);
  - the name (`player_name`) in the title style, and "Member 0000000001" under it in `caption` style;
  - the live-notices setting as a switch row ("Live notices" plus a one-line caption: "Round pairings and your
    finish, while an event runs"), using the switch Settings › Updates already uses for its daily check
    (`label.switch.switch-row` with a `role="switch"` checkbox, `crates/ui/settings/src/updates.rs`), not a button
    whose label flips;
  - "Sign out" as a small text button at the card's end.
  
  The intro paragraph and the four-line notices text are gone. The privacy line stays as one muted `note` under the
  card ("Only reads from TCG+; your sign-in stays on this device"). "Events you imported stay…" moves into the sign-out
  confirmation.
- **Sign out** asks inline (the app's `confirm.rs` pattern, no dialog), saying that imported events stay. Cancel
  leaves everything as it was.
- **No name cached** (profile not fetched yet, offline at first sign-in): the card shows "Bandai TCG+ account" with
  no badge letter and no member line, and the name fills in when the refresh in `check_account` answers.
- **Notifications blocked by the system:** the warning stays, as one line under the switch.
- **Signed out:** one short line ("Import your events from Bandai TCG+") and the sign-in button; the expiry error as
  today.
- **Events screen:** the big "From TCG+" tonal button above the list goes. The user, same day: "i dont like where its
  shown that button and how big it is, should be a simpler image only button". In its place there is one image-only
  button at the right end of the Events top bar (`header.top-bar` in `crates/ui/workspace/src/shell.rs`, after the
  `h1`, pushed right), 40 px like the app's other `.icon-button`s:
  - with a cached name, a round badge with the player's initial (`--primary-container`, the same `InitialBadge` as the
    Settings card, 32 px inside the 40 px target): the usual "account picture, top right" place, which also answers
    "who is signed in";
  - with no name cached, the `CLOUD_DOWNLOAD` icon (`crates/ui/shared/src/icons.rs`, already in the icon font).

  Its accessible name and tooltip (`title`) are "From TCG+ · Player A", or "From TCG+" with no name. A tap opens From
  TCG+ as today. Nothing shows when signed out. No text label, and no row of its own above the list, so the list
  starts higher.
- **From TCG+ screen:** its top bar shows the name under the title in `caption` style, so the person can see which
  account the list belongs to.
- Light and dark; every string in en, es and gl.

### Out of scope
- TCG+'s avatar picture: the profile answer (`crates/platform/tcg_plus/src/answers/profile.rs`) has no image field,
  and loading pictures from TCG+ would add network calls.
- Changing what the sign-in window does (item 32).

### Implementation
1. `crates/ui/tcg_plus/src/section.rs`: replace `SignedIn` and `AccountLines` with an `AccountCard` component in a
   new file `crates/ui/tcg_plus/src/account.rs` (section.rs stays under 200 lines). Pieces: `InitialBadge { name, size }`,
   the name and member lines, `NoticesSwitch`, and `SignOut` with the inline confirm. The initial is the first
   grapheme of the trimmed name, uppercased; there is no badge when the name is empty.
2. `section.rs`: drop the intro paragraph when signed in. Shorten the signed-out text and the privacy note to the
   lines above.
3. `crates/ui/tcg_plus/src/entry.rs`: `TcgPlusEntry` becomes the top-bar icon button, reusing `InitialBadge` (make it
   `pub` in `account.rs`) and the cached `port.account()`. Move its call from `Events` in
   `crates/ui/workspace/src/routes.rs` (above the list) into `TabShell`'s `header.top-bar` in `shell.rs`, shown only on
   the Events tab. Pass `on_open` from there, pushing `Route::TcgPlus {}` as `routes.rs` does now. Remove the old
   `.tcg-plus-entry` row's CSS.
4. `crates/ui/tcg_plus/src/screen.rs`: the name under the title in the `BackBar` area.
5. CSS in the tcg_plus crate's stylesheet: `.account-card`, `.initial-badge`, `.top-bar .tcg-plus-entry` (`margin-left: auto`,
   the 40 px `.icon-button` size). Hover rules only under `@media (hover: hover)`, like the rest of
   `shared.css` (touch screens keep `:hover` stuck otherwise).
6. Strings in `crates/model/i18n/src/locales/{en,es,gl}.rs`, sorted by key in byte order. Delete the keys no longer
   used ("Turn live notices on/off", the long notices text, the intro, "Member number {member}") so the
   unused-key check stays clean.
7. `metadata -m` on every edited file, `-c` on `account.rs`; clippy and fmt clean.

### Tests
- `crates/ui/tcg_plus/tests/tcg_plus/section.rs`: the card shows the name, the member line and the badge letter; with
  no cached name it shows the fallback and no badge; the switch turns notices on and off (`set_live_notices`); sign
  out asks first, and cancel keeps the sign-in; the blocked-notifications line shows only when notices are on and
  blocked.
- `entry.rs` tests: with a name the button shows the initial and is labelled "From TCG+ · <name>"; with none, the
  cloud icon and "From TCG+"; signed out renders nothing; a tap calls `on_open`; it carries no visible text.
- Initial: a name starting with an emoji or a combined letter takes one whole grapheme; spaces are trimmed.
- Rendered (`tests/rendered_rust/test_rs_tcg_plus.py`, Windows, web and Android, light and dark, narrow es): redraw
  `tcg-plus-settings-in-*` and redraw the signed-in `events-*` baselines with the top-bar button (the list now
  starts where the old button row was), then look at each picture.

### Docs
- `docs/user-guide.md` "Bandai TCG+": the account card, the switch, the confirm on sign-out, the name on the Events
  screen.
- `CHANGELOG.md`: "Settings shows your TCG+ account as a compact card; From TCG+ is a small button with your initial in the Events top bar".

### Done when
- [ ] Settings signed in fits the card plus one note, with no paragraph of explanation, in both themes.
- [ ] The Events top bar shows one image-only button (the initial, or the cloud icon) and no "From TCG+" row above the
  list, at 360 px and wide.
- [ ] Rendered baselines redrawn and looked at, on all three targets.
- [ ] en, es, gl complete; unused keys removed; tests green.

## 34. TCG+: a single import never waits behind the list or an import-all run

**Why:** the user, 2026-12-22 (on 2.6.0): "the from tcg+ loading takes forever and after it works i cant import a single
thing and if i get out and go back i have to wait the whole time again". Cause, from the code: every TCG+ request goes
through one owner task (`crates/app/timtapper/src/tcg_plus/owner.rs`, `run` and `Owner::handle`), which handles its
`Command`s strictly one after another. Each call to TCG+ is also paced with a 2 s pause (`DEFAULT_PAUSE`,
`crates/platform/tcg_plus/src/client.rs`). So:
- An **Import** pressed while a listing is loading waits for the whole listing.
- Leaving From TCG+ and coming back sends a **second `Listing`**, which queues behind the first (`use_listing` in
  `crates/ui/tcg_plus/src/screen.rs` reads on every open). The wait doubles, and an Import waits behind both.
- **Import all** (`Command::RunAll`, `Importer::drain` in `crates/platform/tcg_importer/src/importer.rs`) holds the
  owner until the whole queue is done. The user's account has 354 past events, and one import is about six paced calls
  (event, history, standings, final ranking, deck, recipe), so about 12 s each and over an hour for all. Every Import,
  listing, account refresh and live check waits behind it (documented as intended in `docs/development.md`, "The
  owner task", but wrong for the person).

The user added (same day): the import *did* work, but "gave me no visual that it went through when i click the
import", and going back to From TCG+ "i waited longer and nothing showed up". From the code:
- `EventButtons` in `crates/ui/tcg_plus/src/rows.rs` gives the Import button no pressed or working state. Only an
  import-all run dims it.
- On success `report_then_reload` bumps the screen's `reload`. That throws the whole list away: `use_listing` sets
  `Load::Loading`, so the rows are replaced by "Loading your events…", and every page is read from TCG+ again, 20 s
  or more. The person sees their list vanish instead of a confirmation.
- A list that fails for the same reason an import-all run stopped shows nothing at all (`stopped_for` in `screen.rs`
  renders an empty fragment), so the screen can be blank below the run bar.

Item 35 (the list itself) comes after this one.
**Goal:** pressing Import on one event starts it within one paced call, whatever else is going on. The row shows that
it is importing and then that it is done, and the list stays on screen the whole time.

### Behaviour
- **Import during an import-all run:** the run finishes the event it is on, then the single import goes next, then the
  run continues where it was (its counts unchanged). The row shows "Importing…" at once and "Waiting for the current
  event…" while the run finishes its event.
- **Import while the listing loads:** the listing pauses between two pages, the import runs, then the listing
  continues. Both answers still arrive.
- **Two listings asked while one is running** (leave and come back): the second joins the first and gets the same
  answer, never a second set of calls.
- **Live checks:** they keep their place in the line; an open running event is still checked every three minutes.
- **The pacer stays:** never two TCG+ calls at once, the 2 s pause kept. Priority changes only the order.
- **Several imports pressed:** they run in the order pressed; each row shows its own state.
- **A failed import:** the row says why in words (the existing `ImportReason` labels), and the run is unaffected.
- **A finished import:** the row turns to "Imported" with its Open button at once (from the answer's stored id), and a
  short notice says "Imported: <event title>". The list is **not** read from TCG+ again and never leaves the screen;
  only the events list (Events tab) refreshes from the local store (`services.refresh()`).
- **The list never goes blank:** every state shows something. A list refused for the same reason as the stopped run
  still shows a short line ("See above: <reason>") instead of nothing. A reload keeps the old rows on screen with
  "Updating…" above them, instead of swapping them for "Loading your events…".

### Out of scope
- Making calls faster or in parallel: TCG+ blocks bursts (the reason for the pacer).
- Caching the list (item 35).

### Implementation
1. `crates/app/timtapper/src/tcg_plus/owner.rs`: split the commands into an urgent lane (`ImportOne`, `Refresh`,
   `Account`, `Live`, `Reconnect`, `SignedOut`) and the background lane (`RunAll`, `Resume`). Keep one owner, so the
   importer's `&mut self` and pacer are still never shared, but give it two receivers. Each command loop iteration
   takes an urgent command first, with `futures::select_biased!`.
2. `crates/platform/tcg_importer/src/importer.rs`: give `drain` a hook between events,
   `between: impl FnMut() -> Option<…>`, or turn the run into steps (`Importer::run_step(&store) -> StepOutcome`).
   The owner then interleaves: one run step, then any urgent commands, then the next step. Pick the step API, since it
   keeps `drain`'s loop out of the owner's way: `run` becomes a loop over `run_step` for the existing tests.
3. Listing coalescing: the owner keeps the in-flight listing's waiters (`Vec<Reply<Vec<TcgRow>>>`). A `Listing` that
   arrives while one runs adds its reply there, and all are answered together. The listing becomes resumable between
   pages (`list.rs`, `tab_events`): it reads one page per step, so urgent commands can run between pages.
4. `crates/ui/tcg_plus/src/rows.rs` and `screen.rs`: replace `report_then_reload` after a successful import or
   refresh. Update that row in the screen's `Load::Ready` rows in place (`imported = true`, `event_id = Some(id)`),
   post the notifier's success notice with the event's title, and call `services.refresh()` for the Events tab. No
   `reload`. In `use_listing`, a reload while rows are shown keeps them (`Load::Refreshing(rows)`, a new state) with an
   "Updating…" line. `Events` renders a one-line pointer for the `stopped_for` case, not an empty fragment.
5. `crates/ui/tcg_plus/src/rows.rs`: a per-row state (`Idle`, `Waiting`, `Importing`, `Failed(reason)`) instead of
   the screen-wide busy flag. Labels: "Importing…", "Waiting for the current event…" in
   `crates/model/i18n/src/locales/{en,es,gl}.rs`, sorted by key.
6. Logging (`timtapper::tcg_import`): when an urgent command overtakes the run (event ids only, never names).
7. `docs/development.md` "The owner task": replace "commands wait behind it" with the two lanes and the step-wise
   run.

### Tests
- `crates/app/timtapper/src/tcg_plus/owner_tests.rs`, with the fake transport recording call order:
  - an `ImportOne` sent during a three-event run is served after the run's current event, and the run then finishes
    all three;
  - an `ImportOne` during a two-page listing runs between the pages, and both answer;
  - two `Listing`s during one listing produce one set of page calls and two equal answers;
  - the pause is kept between every pair of calls (the fake clock).
- `crates/platform/tcg_importer` tests: `run_step` reports each state (`Imported`, `Skipped`, `Stopped(reason)`,
  `Finished`) and `run` still passes its existing tests.
- Rendered (`tests/rendered_rust/test_rs_tcg_plus.py`): during Import all, pressing Import on another row shows
  "Waiting…" then "Importing…" then imported, on Windows, web and Android.
- Rendered: a single Import (no run) shows "Importing…" on its row, then "Imported" with Open and the success notice,
  while the other rows stay on screen. The fake records no listing call after the import. A listing refused with the
  run's stop reason shows the pointer line, not a blank screen.

### Docs
- `docs/development.md` as in step 6.
- `CHANGELOG.md`: "Importing one TCG+ event no longer waits for the list or for Import all to finish".

### Done when
- [ ] With Import all running on the fake, a single Import completes within one event's time.
- [ ] After an Import the row says Imported with Open, a notice confirms it, and the list never disappears.
- [ ] Leaving and reopening From TCG+ during a listing makes no second set of calls.
- [ ] Tests above pass on all three targets.

## 35. From TCG+ opens at once: the list is kept, shown page by page and refreshed behind it

**Why:** same report as item 34 ("you didnt do pagination did you"). The list is paged on TCG+'s side
(`crates/platform/tcg_importer/src/list.rs`: 50 per page, `PAGE`, up to `MAX_PAGES`), but the screen shows nothing
until every page of both tabs is read (`all_events`). It is also not kept: each visit reads it all again
(`use_listing` in `crates/ui/tcg_plus/src/screen.rs`, `Owner::listing`). For the user's 354 past events that is about
nine paced calls, at least 20 s with the 2 s pause plus TCG+'s own time, on every open. One more risk: if TCG+ answers
fewer than 50 per page while the total says there are more, the offsets jump by 50 and events are silently skipped.
This hasn't been checked live.
After item 34 (which keeps imports from waiting behind the list).
**Goal:** From TCG+ shows the last-known list at once, newest first, refreshes it behind the scenes with a small
"Updating…" line, and loads older pages only when the person scrolls to them.

### Behaviour
- **Opening:** the last list kept on this device shows immediately (offline too), with "Updated <time>". A refresh
  starts at once and reads only the first page of each tab (entered, then the newest 50 past events). New events
  appear at the top, and changed ones (title, date) update in place.
- **Imported marks** come from the local store on every open (no network), so a just-imported event is marked even
  before any refresh.
- **Older events:** the list ends with "Load older events". It loads the next page of past events, and also loads by
  itself when the person scrolls within one screen of the end. It shows "That's all" when TCG+'s total is reached.
- **Import all** still covers every event: it reads the remaining pages itself before it queues them, and its progress
  line says "Reading your event list… (page 3)" while it does.
- **First visit ever** (nothing kept): the first page shows as soon as it arrives, not after all pages.
- **Refresh fails** (offline, blocked, signed out): the kept list stays, and the line says why in words (the existing
  `ImportReason` labels). Nothing is cleared.
- **Sign out** forgets the kept list along with the account.
- **Short pages:** paging goes by the events actually received (the next offset is the current offset plus the events
  received, not plus 50), so a page smaller than asked can't skip events.

### Out of scope
- Showing per-event details (rounds, standings) in the list: only what the list calls already return.
- Item 34's call ordering.

### Implementation
1. Check the live paging once, on the user's own account, read-only and paced as before (direct connection, which the
   user allowed for TCG+): ask `my/event?selected_tab=3&limit=50&offset=0` and check how many events come back against
   `total`. Record it in `docs/development.md` ("Importing TCG+ events", "Checked live").
2. `crates/platform/tcg_importer/src/list.rs`: `tab_events` advances by the events received. Add `first_page(tcg)` and
   `next_page(tcg, cursor)`, with `Cursor { tab, offset, total }`, beside `all_events`, which `queue_unimported` keeps
   using.
3. The kept list: a table `tcg_plus_listing` (id, series title, organiser, start, position, kept_at) in the storage
   crate with a migration (`crates/platform/storage`, next revision after 0007). It is a cache of TCG+'s list, so the
   rows are replaced whole on each refresh. No user data, and not in backups: say so in the backup docs.
   Alternatively keep it as JSON in the settings store under `tcg_plus_listing`, if the storage crate's rules forbid
   cache tables. Check `docs/development.md` "Storage" first and pick the one it allows.
4. `crates/app/timtapper/src/tcg_plus/owner.rs` and `port.rs`: `listing()` answers the kept list at once, then a
   `ListingRefreshed` update (the screen's signal) when the first page arrives; `more()` reads the next page.
5. `crates/ui/tcg_plus/src/screen.rs`: show the kept list, the "Updated …" / "Updating…" line, the end row ("Load
   older events" / "That's all") and the automatic load near the end (an `IntersectionObserver`-style check through
   `document::eval`, or the existing scroll handling in the events list; reuse whichever the events list uses).
6. Strings in en, es and gl, sorted by key; `metadata -m` on every edited file, `-c` on new ones.

### Tests
- `list.rs` unit: a page of 20 when 50 was asked continues at offset 20 (no skipped events); paging stops at `total`
  and at an empty page.
- Storage: the migration and the replace-whole refresh; sign-out clears it; backups don't include it.
- Owner tests: an open answers the kept list without any call; the refresh makes one page call per tab; `more()` makes
  one.
- Rendered (`test_rs_tcg_plus.py`, three targets, light and dark): the kept list shows offline with its "Updated" line;
  scrolling to the end loads the next page; a failed refresh keeps the list and says why.

### Docs
- `docs/development.md` "Importing TCG+ events": the kept list, the paging rule and the live check's result.
- `docs/user-guide.md` "Bandai TCG+": the list opens at once, and older events load as you scroll.
- `CHANGELOG.md`: "From TCG+ opens at once with your last list and loads older events as you scroll".

### Done when
- [ ] A second visit shows the list with no wait, and a refresh adds new events at the top.
- [ ] A first visit shows the newest events after one page call.
- [ ] The live paging check is recorded; short pages can't skip events (test).
- [ ] Tests green on all three targets; en, es and gl complete.

## 36. Imported TCG+ events get their set from the date

**Why:** the user, 2026-12-22, on 2.6.0: "you didnt automatically filled in the set, something you cant get from the tcg+
app? you should be able to know it from the date tho". TCG+ doesn't say which set (format) an event was played in, but
the app already knows it from the date: `set_on(day, codes, releases)` (`crates/model/catalog/src/sets.rs`) picks the
newest main set released by that day. New events use it (`crates/ui/events/src/new_event.rs`), and so does a date
edit (`crates/ui/event/src/edits/date.rs`, `set_on_day`). The import doesn't: `map_event` in
`crates/model/tcg_import/src/map.rs` writes `set_code: None`, so every imported event shows no set, and the set filter
on Events and Stats (`crates/ui/shared/src/filters.rs`, `crates/model/stats/src/filters.rs`) leaves them out.
**Goal:** every imported event, new or already stored, has the set its date falls in, exactly as if it had been entered
by hand that day. A set the person picked themselves is never overwritten.

### Behaviour
- **Importing or refreshing** an event: the set is `set_on(event date, the catalogue's set codes, the stored release
  dates)`, the same call `new_event.rs` makes.
- **Already-imported events with no set** (everything imported with 2.6.0): filled once, the next time the app opens
  the store after this update, only where the set is empty and the person never edited it (`user_edit` has no
  `SetCode` mark for the event).
- **The person edited the set** (`EventField::SetCode` in `user_edit`): the import and the backfill leave it alone. The
  merge already protects marked fields (`crates/model/events/src/imported.rs`), and a test proves it.
- **No release dates known** (a catalogue never synced): `set_on`'s own rule applies (the newest set code). **Dates
  known but the event is older than every set**: no set, as for a hand-made event.
- **Catalogue unreadable** at import time: the event is imported without a set, the error is logged
  (`timtapper::tcg_import`, no names), and the backfill fills it later. The import itself never fails for this.

### Out of scope
- Sub-stages like OP18.1 (item 37, after this one).

### Implementation
1. `crates/model/tcg_import/src/map.rs`: `map_event` takes a third input, `set_on_day: &dyn Fn(&str) -> Option<String>`,
   and sets `set_code: set_on_day(&date)`. Grep every caller (`crates/platform/tcg_importer/src/importer.rs` line ~183,
   the crate's tests) and update them.
2. `crates/platform/tcg_importer/src/importer.rs`: `with_sets(impl Fn(&str) -> Option<String>)` beside
   `with_leaders`, stored like `known_leader` (default: `|_| None`).
3. `crates/app/timtapper/src/tcg_plus/owner.rs`: a `set_on_day(store)` next to `known_leader(store)`, reading
   `store.leaders()` and `store.release_dates()` and calling `set_on`. It logs and answers `None` when the store can't
   be read. Wire it in `importer()`.
4. Backfill: one pass at start-up in the app's TCG+ setup (`crates/app/timtapper/src/tcg_plus/setup.rs`). For every
   stored event with `tcg_plus_event_id` set, `set_code` empty and no `SetCode` user edit, save the set from
   `set_on`. Use the store's existing change API (`changes.rs`, `set_code: Some(Some(code))`) so the save path and
   its checks are the usual ones; the change is not marked as a user edit. Log how many were filled.
5. `metadata -m` on every edited file; clippy and fmt clean.

### Tests
- `crates/model/tcg_import` tests: `map_event` gives the closure's set for the event's date, and `None` when the
  closure answers `None`.
- `crates/platform/tcg_importer` tests: an import with `with_sets` stores the set; a refresh of an event whose set the
  person edited keeps their set.
- App tests (`owner_tests.rs`, or a setup test with an in-memory store): the backfill fills empty sets of imported
  events only, skips edited ones and hand-made events, and running it twice changes nothing more.
- Rendered (`test_rs_tcg_plus.py`): an imported event's screen shows its set; the Events set filter includes it.

### Docs
- `docs/development.md` "Importing TCG+ events": the set comes from the date (`set_on`), plus the backfill.
- `docs/user-guide.md` "Bandai TCG+": imported events get their set from the date; change it on the event like any
  other.
- `CHANGELOG.md`: "Imported TCG+ events get their set from their date, including ones imported before".

### Done when
- [ ] A fresh import shows the right set, and the 2.6.0 imports have theirs after the update.
- [ ] An edited set survives a refresh (test).
- [ ] Tests green; docs updated.

## 37. Format stages: OP18.1 after a structure deck

**Why:** the user, 2026-12-22: "and not only op18 but also what it is rn that is op18.1 since we have the new decks",
then "structure decks". When a structure (starter) deck comes out during a main set, the meta changes. Players call
that stage OP18.1 (and .2 after the next one), but the app only knows OP18. The new decks are ST37 and ST38, released
2026-12-18 (item 30). The release dates are already stored for every set code Limitless lists, ST decks included
(`crates/model/catalog/src/limitless.rs`, `parse_release_dates`, stored by `set_releases`). So the stage can be
worked out from dates, like the set. After item 36.
**Goal:** wherever the app shows an event's set, it shows the stage (OP18, OP18.1, OP18.2…). The Events and Stats set
filters can pick one stage or the whole set.

### Behaviour
- **The stage of an event** with set `S` on day `D` is the number of `ST` releases dated after `S`'s release and on or
  before `D`, and before the next main set's release. 0 shows as plain `OP18`, 1 as `OP18.1`, 2 as `OP18.2`. Only `ST`
  codes count (structure/starter decks), as the user asked. Extra boosters (`EB`) and premium boosters (`PRB`) don't
  count: keep the counted prefixes in one constant (`STAGE_PREFIXES = ["ST"]`) so adding EB later is a one-line
  change.
- **Several ST decks out the same day** (ST37 and ST38 on 2026-12-18) count as one stage: count distinct release
  days, not codes.
- **The stage is derived, never stored:** it is worked out from the event's date, its stored set code and the release
  dates. It follows a date edit at once, and a corrected release date fixes every event. The set the person picked
  stays the stored field. Picking a set by hand picks the set; its stage still comes from the date.
- **Unknown dates** (a set with no release date, or no ST dates known): plain set code, no stage.
- **Where it shows:** the event screen's format line (`crates/ui/event/src/header/format.rs`), the Events list cards
  if they show the set, share images if they print the set, and the set filter lists.
- **Filters** (`crates/ui/shared/src/filters.rs`, `crates/model/stats/src/filters.rs`): the set list shows each set,
  then its stages under it (OP18, OP18.1). OP18 matches every stage of OP18; OP18.1 matches only that stage. The
  remembered filter keeps working: a stored `OP18` still means the whole set.
- **Backups** keep only the set code, as today. The stage is derived again after a restore.

### Out of scope
- Typing a stage by hand: it always follows the dates.
- Stages for EB or PRB releases (the constant makes it a later one-line change if the user asks).

### Implementation
1. `crates/model/catalog/src/sets.rs`: `pub fn stage_on(day, set_code, releases) -> Option<u32>` and
   `pub fn stage_label(set_code, stage) -> String`, plus `STAGE_PREFIXES`. Pure functions, unit-tested.
2. A small `Format { set: String, stage: Option<u32> }` view type in the catalog crate, built once per screen from the
   release dates the store already loads (`release_dates()`), so screens don't each re-read the store.
3. `crates/ui/event/src/header/format.rs` and every other place that prints an event's set (grep `set_code` in
   `crates/ui` and the share crate): print `stage_label`.
4. Filters: `crates/model/stats/src/filters.rs` gets `stage: Option<u32>` beside `set_code`; matching uses
   `stage_on`. Update `crates/ui/stats/src/scope.rs`, `crates/ui/events/src/list.rs` and
   `crates/ui/shared/src/filters.rs` (the set dropdown lists the stages under their set). The filter's settings key
   stores `OP18.1` for a stage, and an old `OP18` value still parses as the whole set.
5. Strings: none new beyond the label shape (digits). If a word is needed ("all of OP18"), add it in en, es and gl,
   sorted by key.
6. `metadata -m` on every edited file; clippy and fmt clean.

### Tests
- `sets.rs` unit tests:
  - before any ST release after OP18 the stage is 0;
  - on the ST37/ST38 day it is 1 (same day counts once);
  - after a second ST date it is 2;
  - an ST dated after the next main set doesn't count for the previous one;
  - no dates means no stage;
  - labels are `OP18`, `OP18.1`.
- Stats filter tests: OP18 matches stages 0 and 1; OP18.1 only stage 1; an old stored `OP18` filter still works.
- Rendered: the event screen shows `OP18.1` for an event after 2026-12-18 with the bundled dates; the set filter lists
  OP18 and OP18.1; light and dark, three targets.

### Docs
- `docs/user-guide.md` (Events, Stats): what OP18.1 means (a structure deck came out during OP18) and the filter.
- `docs/development.md`: `stage_on`, the ST-only rule and why, and that stages are derived.
- `CHANGELOG.md`: "Sets show their stage after each structure deck (OP18.1), and the filters can pick a stage".

### Done when
- [ ] An event on or after 2026-12-18 shows OP18.1, and one before it OP18 (with the real release dates).
- [ ] The filters pick a stage or the whole set, and old saved filters still work.
- [ ] Tests green on all three targets.

## 38. The leader picker's search starts empty after a pick

**Why:** the user, 2026-12-22, filling the leaders of an event imported from TCG+ (each round shows "Leader to fill"):
"you need to reset the field of the leader name cuz it remains from one to the next". The picker sheet remembers its
search between openings (`crates/ui/shared/src/leader_picker/memory.rs`: `PICKER_QUERY` is read when the sheet opens
and written on close by `remember_on_close`). So after searching "Luffy" and picking him for round 1, round 2's picker
opens with "Luffy" already typed and shows only Luffys. The person has to clear it every time. Remembering made sense
for a search left half-typed. After a pick, the search has done its job.
**Goal:** after a leader is picked, the next picker opens with an empty search. A search closed without a pick is still
there next time. The colour chips and the set stay remembered as they are now.

### Behaviour
- **Pick a leader** (a result row, the stand-in, or Enter on the highlighted one): the remembered search becomes empty.
  The next opening, anywhere in the app (own leader, a round's opponent, a new event), shows the whole list under the
  remembered colours and set.
- **Close without picking** (scrim, close mark, Escape, Android back): the typed search is kept, as today, so a search
  interrupted halfway isn't lost.
- **Colours and set:** unchanged, still remembered across picks. They are filters ("I'm in OP18"), not one name.
- The search field gets the focus on opening, as today, so the next name can be typed at once.

### Out of scope
- Clearing the colour and set filters after a pick.
- Making the picker step through rounds by itself (one round after another): a separate idea if wanted.

### Implementation
1. `crates/ui/shared/src/leader_picker/memory.rs`: add `PickerFilters::forget_query()` (or an `on_picked` callback):
   it sets the waiting `typed` text to empty, so `remember_on_close` writes "" when the sheet drops (and writes nothing
   if the sheet opened empty, by `query_to_save`).
2. `crates/ui/shared/src/leader_picker/sheet.rs`, `on_pick` in `PickerBody`: call it before `picker.close()` and
   `request.on_pick.run(leader)`. The stand-in and keyboard picks go through the same `on_pick`; check with a grep that
   no other path picks.
3. Update the module doc of `memory.rs` ("the search is written when the sheet closes" now adds "emptied after a
   pick").
4. `metadata -m` on both files; clippy and fmt clean.

### Tests
- `crates/ui/shared/tests/shared/overlays.rs`, beside the existing `PICKER_QUERY` test:
  - type "treasure", pick a leader, reopen: the search is empty and the full list shows;
  - type, close without picking, reopen: the text is kept;
  - colours and set survive a pick.
- `memory.rs` unit: `query_to_save` with the emptied text writes "" when the sheet opened with text, and nothing when it
  opened empty.
- Rendered (`tests/rendered_rust`, the round leader flow on an imported event with two "Leader to fill" rounds): pick
  round 1's opponent by search, open round 2's picker, the field is empty; Windows, web and Android.

### Docs
- `docs/user-guide.md` "Leader picker": the search clears after you pick; colours and set stay.
- `CHANGELOG.md`: "The leader picker's search starts empty after you pick a leader, so filling round after round needs no
  clearing".

### Done when
- [ ] Filling two rounds' leaders in a row needs no clearing of the search.
- [ ] A search closed without a pick is still there; colours and set still remembered.
- [ ] Tests green on all three targets.

## 39. Finished events: closed to new rounds, with Finish and Reopen

**Why:** the user, 2026-12-22: "we still dont mark the events as finished and close them to not be able to add more
rounds". An event has no finished state today:
- `Event` (`crates/model/events/src/event.rs`) holds a placement and a "dropped" flag, but nothing says it is over.
- The event screen always offers **Add round** and **Add bye** (`AddRound` in `crates/ui/event/src/page/rounds.rs`;
  only `ROUNDS_MAX` stops them).
- A past event, or one imported complete from TCG+, invites rounds that never happened, and nothing shows which events
  are still being played.
Item 40 (TCG+ closing imported events) comes after this one.
**Goal:** an event is either in progress or finished. A finished one shows a "Finished" tag and no Add round or Add bye
buttons. One tap finishes an event and one tap reopens it. Past events are finished by themselves.

### Behaviour
- **Finish:** the event screen of an event in progress has **Finish event** (a tonal button under the rounds, beside
  Add round). It marks the event finished. No confirmation is needed, since Reopen undoes it; a short notice says
  "Event finished" with **Undo**, using the app's notifier action if it has one, else Reopen is the undo.
- **Finished:** a "Finished" tag in the event's header and on its Events list card. Add round and Add bye are gone,
  with a muted line in their place: "This event is finished. Reopen it to add rounds." Existing rounds stay fully
  editable (leaders, results, notes): imported events still need their leaders filled (item 38). Placement, players
  and the other fields stay editable too.
- **Reopen:** a small text button in the finished line. The event is in progress again, with Add round back.
- **By itself:** an event whose date is before today (the device's local day) counts as finished, unless it was
  reopened. At start-up and at each midnight while the app runs, events in progress dated before today become
  finished. An event reopened by hand stays open until finished again (it carries the user-edit mark below).
- **New events** start in progress.
- **Stats and the simulator** are unchanged: finished is only about adding rounds and the tag. The "On track for" line
  on the event screen shows only while the event is in progress.
- **Events list:** in-progress events dated today get an "In progress" tag (the existing "Today" tag stays for
  imported live ones; don't show both, In progress wins).
- Every string in en, es and gl, sorted by key in byte order.

### Out of scope
- Locking a finished event's fields: only adding rounds is closed.
- TCG+'s own end of an event (item 40).

### Implementation
1. Schema: a new revision 0008 (`crates/platform/storage/src/migrate_0008.sql`, wired in `migrate.rs` like 0007). The
   `event` table gets `finished INTEGER NOT NULL DEFAULT 0 CHECK (finished IN (0, 1))`. The migration sets
   `finished = 1` for every event dated before the migration's day, so 2.6.0's past events arrive closed. Update
   `schema.sql` and the schema docs.
2. `crates/model/events`: `Event.finished: bool`; `EventChange.finished: Option<bool>` in `changes.rs`; a new
   `EventField::Finished` in `provenance.rs`, so a hand Finish or Reopen is a user edit that an import won't override
   (item 40). Store reads and writes (`crates/platform/storage/src/read.rs`, `write_event.rs`, `write_imported.rs`).
3. Backup: format v5 (`crates/model/backup/src/lib.rs`, `VERSION = 5`, `READABLE_VERSIONS` keeps 1–4). Events carry
   `finished`. Reading v1–v4 derives it from the date (before the restore's day means finished). Add a new golden
   `tests/golden/v5.json`; v4's stays and is read.
4. The day rule: `crates/app/timtapper` runs `finish_past_events(today)` at start-up and when the local day changes
   (the app already has a clock crate, `timtapper-clock`; reuse its day tick if there is one, else a timer to the next
   local midnight). It finishes in-progress events dated before today without a Finished user edit, using the store's
   change API, and doesn't mark the change as a user edit.
5. UI, `crates/ui/event/src/page/rounds.rs`: `Rounds` shows `AddRound` plus **Finish event** when in progress, and the
   finished line with **Reopen** when finished. The header tag goes in `crates/ui/event/src/header`, and the list card
   tag in `crates/ui/events/src` (the card component). Hide "On track for" when finished.
6. Strings: "Finish event", "Event finished", "Finished", "In progress", "Reopen", "This event is finished. Reopen it
   to add rounds." in `crates/model/i18n/src/locales/{en,es,gl}.rs`.
7. `metadata -m` on every edited file, `-c` on the new SQL; clippy, fmt and wasm check clean.

### Tests
- Storage: the 0008 migration on a 0007 database with a past event, a today's event and a future one (the past one is
  finished, the others aren't); the CHECK refuses 2; reads and writes round-trip `finished`.
- Backup: v5 round trip; v4 golden read gives finished from the date; the v5 golden.
- Model: `EventField::Finished` marks; `finish_past_events` finishes only past, in-progress, unmarked events; running
  it twice changes nothing.
- UI (`crates/ui/event/tests`): an in-progress event shows Add round and Finish; Finish hides them and shows the line
  and Reopen; Reopen brings them back; rounds of a finished event stay editable.
- Rendered (`tests/rendered_rust`): the finished event screen and the list tags, light and dark, Windows, web,
  Android; redraw any baseline the tag changes and look at each.

### Docs
- `docs/user-guide.md` (Events): finished and in-progress events, Finish, Reopen, and past events closing by
  themselves.
- `docs/development.md`: schema 0008, backup v5, the day rule.
- `CHANGELOG.md`: "Events can be finished: a finished event takes no new rounds, past events finish by themselves, and
  Reopen undoes it". A schema line: "The database moves to revision 0008 (an event's finished state)".

### Done when
- [ ] A finished event offers no Add round or Add bye, and Reopen brings them back.
- [ ] After the update, past events show Finished and today's are in progress.
- [ ] Backups v1–v5 read; migration tested; rendered checks on three targets.

## 40. Imported TCG+ events close themselves when TCG+ says they're over

**Why:** after item 39. The importer already knows when an event is over: `Outcome::Finished` in
`crates/model/tcg_import/src/input.rs`, set when TCG+'s final results (`ranking/event_result`) are out ("Finished" in
`docs/development.md`, "Importing TCG+ events"). `map_event` (`crates/model/tcg_import/src/map.rs`) uses it only for the
placement and the drop. A running imported event should stay open while it is played (the live follow-up adds rounds to
it) and close as soon as TCG+ publishes the results.
**Goal:** an imported event is finished exactly when TCG+ has its final results; until then it is in progress, whatever
its date.

### Behaviour
- **Import or refresh with `Outcome::Finished`:** the event is finished. **Running** (no final results yet): in
  progress, also past midnight. Item 39's day rule skips imported events whose last refresh said running; they close
  when a refresh sees the results.
- **The live follow-up** (`crates/ui/tcg_plus/src/live.rs`, every three minutes): when it sees the event finished, it
  stops for that event (no more checks) and the screen shows the Finished tag at once.
- **The person finished or reopened it by hand** (the `EventField::Finished` user edit from item 39): the import never
  changes it.
- **Events imported before item 39** take the migration's date rule, and the next refresh corrects them from TCG+.

### Implementation
1. `crates/model/events/src/imported.rs`: `ImportedEvent.finished: bool`, merged like the other fields, so a
   `Finished` user edit wins.
2. `crates/model/tcg_import/src/map.rs`: `finished: input.outcome == Outcome::Finished`.
3. Item 39's `finish_past_events`: skip events with `tcg_plus_event_id` set.
4. `crates/ui/tcg_plus/src/live.rs` and `crates/app/timtapper/src/tcg_plus/live.rs`: stop following an event once
   it is stored finished.
5. `metadata -m` on every edited file.

### Tests
- `map_event`: Finished gives `finished = true`, running gives false.
- Merge: a hand Reopen survives a refresh that says Finished.
- Day rule: a running imported event dated yesterday stays in progress.
- Live: the follow-up stops after the refresh that finishes the event (owner tests with the fake).

### Docs
- `docs/development.md` "Importing TCG+ events": finished follows TCG+'s final results.
- `CHANGELOG.md`: "Imported TCG+ events close themselves when TCG+ publishes the final results".

### Done when
- [ ] An imported finished event shows Finished; a running one stays open past midnight and closes at the results.
- [ ] Tests green.

## 41. The TCG+ tag sits on each value and stays when you add dice

**Why:** the user, 2026-12-22: "the win or loss i can get from tcg+ good. but when i add the dice and so on that tcg+ tag
goes away, how about we put that tag under each element so it never goes away". A round keeps one "TCG+" tag for all
its games (`TcgTag { provenance: round_field(&round, RoundField::Games) }` in
`crates/ui/event/src/round_tile.rs`). `RoundField::Games` covers both a game's result and its turn order (die roll,
who chose, first or second: `went_first`, `chose_turn`). Any change to a game marks the whole field as the person's
(`write_round.rs`: `mark_round(... RoundField::Games)`), so logging the dice removes the tag from results that really
came from TCG+.

It is a data bug too. A round with that mark is skipped by every later refresh (`write_imported_rounds.rs`:
`if stored.user_set.contains(&RoundField::Games) { return Ok(()) }`). So in a running best-of-three, entering game 1's
dice stops games 2 and 3's results from ever arriving from TCG+.
**Goal:** the TCG+ tag sits next to each value TCG+ gave (each game's result, the table and opponent line, the
event's placement and players) and stays there. It goes away only from a value the person changed. Dice and turn
order entered by hand never block TCG+'s results.

### Behaviour
- **Provenance per value:** a game's result and its turn order are separate fields. Entering dice or turn order marks
  only the turn order as the person's; the result keeps its TCG+ tag, and refreshes keep updating results the person
  hasn't changed.
- **Where the tags are:** a small "TCG+" tag (the existing `.tcg-tag` style, `crates/ui/event/src/tcg.rs`) beside
  each element that came from TCG+:
  - each game's result badge (in `GameBadges`, `crates/ui/event/src/badges.rs`, and in a best-of-one round's head);
  - the table and opponent line (`GatheredLine`, as today);
  - the event header's placement and player count;
  - the round's best-of.

  Nothing the person entered carries a tag. The round-level tag in the head goes; the per-value tags replace it.
- **Changing a result by hand:** that game's result loses its tag, and refreshes leave that game's result alone.
  Other games keep theirs.
- **Narrow screens (360 px):** tags never wrap a badge row onto two lines. If a game line has no room, the tag is a
  6 px dot in the tag colour with the same tooltip ("Gathered from Bandai TCG+"), chosen by a container query on the
  game line, and the dot gets its own `aria-label`.
- **Existing marks:** stored `games` marks (`user_edit.field = 'games'`) become `turn_order` marks in a migration. In
  2.6.0, TCG+ gives every result, so a `games` mark almost always came from dice. Moving them lets the results update
  and show their tag again. A result the person really changed by hand in 2.6.0 may be replaced by TCG+'s on the next
  refresh. Accept that and say so in the changelog: TCG+'s result is the official one.

### Out of scope
- Tags on fields TCG+ never gives (leaders, dice, notes).
- Item 42's store field (it gets its tag through the same mechanism once it exists).

### Implementation
1. `crates/model/events/src/provenance.rs`: replace `RoundField::Games` with `Results` (`"results"`) and `TurnOrder`
   (`"turn_order"`). Make them per game if the storage allows (`user_edit` keyed by match and field; add the game number
   to the key, `results:2`, so one game's hand change doesn't freeze the others). `ALL` and `key()` updated. Grep every
   use: `write_round.rs`, `write_imported_rounds.rs`, `crates/ui/event/src/tcg.rs` and their tests.
2. `crates/platform/storage/src/write_round.rs`: a game change marks `Results(game_no)` only when `result` changed,
   and `TurnOrder(game_no)` only when `went_first` or `chose_turn` changed.
3. `crates/platform/storage/src/write_imported_rounds.rs`: `write_gathered_games` writes each game's result unless
   that game's `Results` is marked, and its turn order unless `TurnOrder` is marked (TCG+ gives none today; keep the
   rule for when it does).
4. Migration (the next schema revision after item 39's): `UPDATE user_edit SET field = 'turn_order' WHERE
   field = 'games'` on round rows, written for the per-game keys of step 1 (one row per game the round has).
5. UI: `crates/ui/event/src/tcg.rs` gets `game_result_field(round, game_no)`. `GameBadges` and the head of a
   best-of-one round show `TcgTag` beside the result badge. Remove the round-level `TcgTag` from `round_tile.rs`. Add
   the header tags for placement and players where `crates/ui/event/src/header.rs` shows them (they already have
   `EventField` marks). Add the dot form's CSS with a container query.
6. `metadata -m` on every edited file; clippy, fmt and wasm check clean.

### Tests
- Storage:
  - entering dice on game 1 of an imported Bo3 leaves `Results` unmarked;
  - a refresh then writes games 2 and 3's results;
  - a hand-changed game 2 result survives a refresh while game 3 updates;
  - the migration turns `games` into `turn_order`.
- UI (`crates/ui/event/tests`): each TCG+ result shows a tag and keeps it after dice are entered; a hand-changed result
  loses only its own tag.
- Rendered: an imported Bo3 round with dice entered shows a tag on each result, Bo1 too, at 360 px (dot form) and
  wide, light and dark, three targets; redraw and look at the affected baselines.

### Docs
- `docs/user-guide.md` (Bandai TCG+): the tag marks each value from TCG+; your own entries never remove it, and
  changing a value removes only that value's tag.
- `docs/development.md` "Importing TCG+ events": the per-game `results` and `turn_order` marks and the migration.
- `CHANGELOG.md`: "Each value from TCG+ keeps its own TCG+ tag; entering dice no longer hides it or stops later
  results from arriving".

### Done when
- [ ] After entering dice in an imported Bo3, every TCG+ result still shows its tag, and games 2–3 still arrive.
- [ ] A result changed by hand loses only its own tag.
- [ ] Tests green; baselines looked at on three targets.

## 42. A Store field for events, filled from TCG+ instead of the notes

**Why:** the user, 2026-12-22: "the store, add a new field for it instead of putting it on the notes". An imported
event's store (TCG+'s `organizer_name`) is written into the notes (`notes: non_blank(input.organizer.as_deref())` in
`map_event`, `crates/model/tcg_import/src/map.rs`). Hand-made events have no place for a store but the notes. The
notes then mix the store with the person's own words, and nothing can show or filter by store.
**Goal:** every event has a **Store** field, shown under its name. Imports fill it from TCG+ (with the TCG+ tag), the
person can type it for their own events, and the notes are theirs alone.

### Behaviour
- **Event screen:** a Store line under the name in the header, edited inline like the other header fields (no dialog).
  Empty is allowed. At most 120 characters, like other names. Imported values carry the TCG+ tag (per item 41) until
  edited.
- **New events:** Store is empty. Suggestions while typing come from the stores already used (most used first), so the
  local store is one tap.
- **Imports and refreshes:** fill Store from `organizer_name` and leave the notes alone. A Store the person edited
  (`EventField::Store` user edit) is never overwritten.
- **Existing imported events:** where the notes equal the TCG+ organiser exactly (trimmed) and the notes were never
  edited (no `Notes` user edit), the migration moves that text into Store and empties the notes. Anything else stays
  in the notes untouched, so nothing the person wrote is lost.
- **Events list card:** the store shows in the card's meta line (after the date) when set.
- **Search:** the Events search also matches the store.
- **Backups:** carry `store`. Older backups read with an empty store.
- The event name's fallback (`name_of` uses the organiser when the series title is blank) stays as is.
- Every string in en, es and gl.

### Out of scope
- Stats or filters by store (a later idea, once stores are recorded).

### Implementation
1. Schema: the next revision after items 39 and 41. `event.store TEXT NOT NULL DEFAULT ''
   CHECK (length(store) <= 120)`. The migration moves imported notes as described above, in SQL, in one transaction.
2. `crates/model/events`: `Event.store`, `EventChange.store`, `ImportedEvent.store`, `EventField::Store`. Storage reads
   and writes (`read.rs`, `write_event.rs`, `write_imported.rs`).
3. `crates/model/tcg_import/src/map.rs`: `store: non_blank(organizer)`, `notes: String::new()`. Update the crate's
   tests.
4. Backup: add `store` (the backup version item 39 brings, or the next one if it's already released), with
   v1–previous read as empty. Golden file updated.
5. UI: the header field in `crates/ui/event/src/header.rs` (with the inline editor pattern of `edits/text*`), the
   suggestions from a store query (`distinct store, count(*) ... order by count desc`), the card line in
   `crates/ui/events/src/tile.rs`, search in `crates/ui/events/src/list.rs`.
6. Strings ("Store", "Add the store") in `crates/model/i18n/src/locales/{en,es,gl}.rs`, sorted by key.
7. `metadata -m` on every edited file; clippy, fmt and wasm check clean.

### Tests
- Migration: an imported event whose notes equal the organiser gets them as Store and empty notes; one with edited or
  different notes keeps them; hand-made events get an empty store.
- Import: Store filled and notes empty; a hand-edited Store survives a refresh.
- Backup round trip with `store`; an older golden reads with an empty one.
- UI: edit inline, the suggestions order, the card line, search by store.
- Rendered: the header and the card with a store, light and dark, three targets; redraw and look at the baselines.

### Docs
- `docs/user-guide.md` (Events and Bandai TCG+): the Store field and that imports fill it.
- `docs/development.md`: the schema change and the notes migration rule.
- `CHANGELOG.md`: "Events have a Store field; TCG+ imports fill it instead of the notes, and earlier imports are moved
  over".

### Done when
- [ ] Imported events show their store in the Store field with the TCG+ tag, and empty notes.
- [ ] 2.6.0 imports are moved over; notes the person wrote are untouched.
- [ ] Tests green; baselines looked at on three targets.

## 43. Standings show the players' names

**Why:** the user, 2026-12-22, on 2.6.0: "the standings you show me have no player names". The event screen's standings
table (`crates/ui/event/src/standings_table.rs`, `span.standings-name` from `row.player_name`) shows blank names for
imported events. The names are stored (`standing.player_name`, `crates/platform/storage/src/migrate_0007.sql`). The
likely cause is in `row_of` (`crates/platform/tcg_importer/src/adapt.rs`): the name is `standing.display_name`,
falling back to the first player's `player_name` only when `display_name` is *missing*. If TCG+ sends `display_name`
as an empty string for one-player (non-team) rows, every name comes out blank, since `Some("")` never falls back.
The 2026-12-21 live check looked at ranks, records and tiebreakers, not names.
**Goal:** every standings row shows the player's name as TCG+ shows it, and the person's own row stays highlighted.

### Behaviour
- The name is the row's `display_name` when it isn't blank (teams), else the first player's `player_name`, else the
  member number ("#0000000123"), else "Hidden player" when TCG+ hides the row (`is_user_data_hidden`). Never an empty
  cell.
- Events already imported get their names on their next refresh, with no other action. Refresh, already on the event
  screen, re-reads the standings and replaces them.
- Names are not logged (as now: the logs carry counts and ids only).

### Implementation
1. Confirm the cause with one paced, read-only `event/{id}/standing` call on the user's own account for event 8833538
   (direct connection, which the user allowed for TCG+). Read `rankings[0].display_name` and `users[0].player_name`.
   Keep the answer only in the scratchpad, never in the repo, and delete it after. Note the finding (shape only, no
   names) in `docs/development.md` "Importing TCG+ events", "Checked live".
2. `crates/platform/tcg_importer/src/adapt.rs`, `row_of`: treat a blank `display_name` (after trimming) as missing,
   then apply the fallbacks above. If the live answer shows another cause, fix that instead and note it.
3. `crates/model/tcg_import/src/standings.rs`: the "Hidden player" and member fallbacks (`player_name` stays
   `NOT NULL`). Add the string in `crates/model/i18n/src/locales/{en,es,gl}.rs` if it is shown translated. Otherwise
   store a neutral marker and translate it in `standings_table.rs`: prefer this, so a language change also changes
   stored rows.
4. Add a test fixture built from the confirmed shape: fake names only, never the real ones.
5. `metadata -m` on every edited file.

### Tests
- `adapt.rs` unit: an empty `display_name` with a named player gives the player's name; a team name wins; no name gives
  the member number; a hidden row gives the hidden marker.
- Importer test: an import with the fixture stores the names; a refresh of an event stored with blank names fills them.
- Rendered (`test_rs_tcg_plus.py`): the standings table shows names (the fake TCG+ in
  `tests/rendered_rust/fake_tcg_plus.py` sends `display_name: ""` like the real one); light and dark, three targets.

### Docs
- `docs/development.md` as in step 1.
- `CHANGELOG.md`: "Standings show the players' names (imported events get them at their next refresh)".

### Done when
- [ ] An imported event's standings show every player's name after a refresh.
- [ ] The fake TCG+ matches the real answer's shape, and the tests pass.

## 44. A round icon-only New event button that never hides the last card

**Why:** the user, 2026-12-22: "the new event button also needs to be improved". Asked what bothers them, they chose
"too big / covers cards". Today the Events tab has a floating pill, "+ New event" (`button.fab` in
`crates/ui/events/src/tab.rs`; `.fab` in `crates/ui/shared/assets/shared.css`: `position: fixed; right: 16px;
bottom: 96px`, 56 px high, text label). It is wide and sits over the list's lower right. In the Android baseline
`tests/rendered_rust/baselines/android/events-dark.png` it covers most of a card's bottom half (its record badges).
The screen's bottom padding (`.screen { padding: 8px 16px 96px }`) only clears the navigation bar, so even scrolled to
the very end the last card ends behind the button. This goes with item 33, which also trades a big text button for an
image-only one.
**Goal:** a round 56 px "+" button with no text, in the same corner. At the end of the list, every card is fully
visible above it.

### Behaviour
- **The button:** a circle, 56 px, the `ADD` icon (24 px) centred, the same colours and shadow as today
  (`--primary-container`, the existing box-shadow). No visible text. Its accessible name and tooltip (`title`) say "New
  event". It stays a `button` with `data-testid="new-event"`, so the tests and keyboard use keep working.
- **Place:** unchanged corner, `right: 16px`, `bottom: 96px` above the navigation bar. With the safe-area inset on
  Android when the system adds one, as the nav bar does.
- **Never hiding a card at the end:** the Events screen's bottom padding grows by the button's height plus 16 px
  (96 + 56 + 16 = 168 px), so the last card scrolls fully above it. Only the Events tab gets the extra room, since only
  it has the button.
- **While scrolling** a card can pass under the round button; that is the nature of a floating button and covers far
  less than the pill.
- **Wide windows** (the screen's 760 px column): the button stays at the column's right edge, not the window's, so it
  sits beside the list on a wide desktop window (`right: max(16px, calc((100vw - 760px) / 2 + 16px))`).
- **Hover** only under `@media (hover: hover)` (touch screens keep `:hover` stuck otherwise); a visible focus ring
  for the keyboard.

### Out of scope
- Moving the button into the top bar, hiding it on scroll, or a menu (the user picked only "too big / covers cards").

### Implementation
1. `crates/ui/events/src/tab.rs`: drop the `{tr("New event")}` text child. Add `"aria-label"` and `title` with
   `tr("New event")` (the existing key, so no locale change).
2. `crates/ui/shared/assets/shared.css`, `.fab`: `width: 56px; height: 56px; padding: 0; border-radius: 50%;
   justify-content: center`. Remove `.fab > :first-child { margin-right: 8px }`. Add the wide-window `right` above.
3. `crates/ui/events/assets/events.css` (the tab's stylesheet, `EVENTS_CSS`): give the Events screen's last child
   `margin-bottom: 72px` (56 + 16), or a `.screen.events` bottom padding of 168 px. Use whichever the tab's markup
   allows without touching other tabs.
4. `metadata -m` on every edited file.

### Tests
- Rendered (`tests/rendered_rust`): the events baselines (`events-*`, `events-filters-*`, `banner-*`, Android,
  Windows, web, light and dark, narrow) are redrawn with the round button. Look at each.
- A new rendered check: scrolled to the end of a long list, the last card's bounding box ends above the button's top
  (no overlap); at 360 px and wide.
- The button's accessible name is "New event" in en, es and gl (the existing key); `test_rs_shell.py`'s
  `tap("new-event")` still works.

### Docs
- `docs/user-guide.md` (Events): the round "+" button makes a new event.
- `CHANGELOG.md`: "The New event button is a round + that no longer covers the last event".

### Done when
- [ ] The button is a round "+" with no text, named "New event" for screen readers.
- [ ] Scrolled to the end, no card is covered (check passes at 360 px and wide).
- [ ] Baselines redrawn and looked at on three targets.

## 45. The opponent's name leads an imported round; the table is a small detail

**Why:** the user, 2026-12-22: "i dont like how you shown table and name of the person. the name of the person is more
important and should be given a more special way of showing it". In an imported round
(`tests/rendered_rust/baselines/android/tcg-plus-event-standings-dark.png`, the "R1" tile at the bottom), the head shows:
- "R1", a grey colour bar and a blank portrait with **nothing** beside it (the leader isn't known yet: `Opponent` in
  `crates/ui/event/src/round_tile.rs` passes an empty placeholder), then the dice, turn and result badges and a TCG+
  tag;
- under it, "Leader to fill";
- at the very bottom, in small muted text, "TCG+ Table 4 · Player B" (`GatheredLine`, `p.row-gathered`).

The opponent's name, the one thing the person recognises the round by, is the smallest text on the tile, joined to the
table number as if they weighed the same. The empty space beside the portrait is where a name belongs.
**Goal:** in a round TCG+ gave, the opponent's name is the round's title: bold, beside the portrait where a leader's
name sits in a hand-made round. The leader (or "Leader to fill") goes under it, and the table is a small muted detail.

### Behaviour
- **Imported round with a name:** the head's text block beside the portrait has two lines:
  - **line 1:** the opponent's name in the round title style (the size and weight a leader's name has in a hand-made
    round, `bye-name`/leader row title), cut with an ellipsis at the block's width;
  - **line 2**, in caption style: the opponent's leader (its short name) when picked, else the "Leader to fill" button
    (moved here from its own line), then " · Table 4" in muted caption text.

  The TCG+ tag (item 41's per-value tag) sits after the name, not before the line.
- **Hand-made rounds** (no name from TCG+): unchanged, the leader's name leads as today.
- **No table** given: line 2 is only the leader or "Leader to fill". **No name but a table** (TCG+ hid it): line 1 is the
  leader or "Opponent", line 2 has the table.
- **Bye:** unchanged ("Bye", "Automatic win").
- **The separate `row-gathered` line goes away:** nothing below the head repeats the name or the table.
- **Narrow (360 px):** the badges keep their place on the right. The name block shrinks first (ellipsis), never the
  badges. Check `tcg-plus-event-*` at the narrow size.
- **Screen readers:** the round toggle's accessible name reads "Round 1, Player B, table 4", in the app's words in
  en, es, gl.

### Out of scope
- Leaders or anything else from TCG+ (TCG+ doesn't give opponents' leaders).
- Item 41's per-value tags beyond moving this one.

### Implementation
1. `crates/ui/event/src/round_tile.rs`: `Opponent` takes the whole round. When `round.opponent_name` is set and the
   round isn't a bye, render the two-line block: line 1 the name plus `TcgTag`; line 2 the leader's short name or the
   `LeaderToFill` button, plus the table caption from the existing "Table {table}" string. Remove `GatheredLine` and
   its call. Remove the separate `LeaderToFill` call in the head when the block shows it.
2. The `LeaderRow` used for hand-made rounds stays as is. Keep the new block in its own small component
   (`NamedOpponent`) so `round_tile.rs` stays readable and under 200 lines (split into `round_tile/` if it grows past).
3. CSS (the event crate's stylesheet): `.named-opponent` (a flex column, `min-width: 0`), `.opponent-name` (the
   round-title size and weight, `text-overflow: ellipsis`), `.opponent-detail` (caption, muted); drop `.row-gathered`.
4. The toggle's `aria-label` with a new string "Round {round}, {name}, table {table}" (and the variants without a
   table) in `crates/model/i18n/src/locales/{en,es,gl}.rs`, sorted by key.
5. `metadata -m` on every edited file; clippy and fmt clean.

### Tests
- `crates/ui/event/tests`: an imported round with a name and table shows the name in the title element and the table
  in the detail; one with a picked leader shows the leader in the detail; a hand-made round renders as before; a bye
  as before; the aria-label wording in each case.
- Rendered (`test_rs_tcg_plus.py`): redraw `tcg-plus-event-*` (and any baseline showing an imported round), wide and
  360 px, light and dark, three targets, with a long fake name to show the ellipsis. Look at each picture.

### Docs
- `docs/user-guide.md` (Bandai TCG+): imported rounds show the opponent's name first, then the leader and the table.
- `CHANGELOG.md`: "Imported rounds lead with the opponent's name; the table is a small detail under it".

### Done when
- [ ] An imported round's name is its title, beside the portrait; the table is a muted detail; no separate bottom line.
- [ ] Long names cut cleanly at 360 px without moving the badges.
- [ ] Baselines redrawn and looked at on three targets.

## 46. Stats by opponent: your record against each person

**Why:** the user, 2026-12-22: "also on the stats i wanna see stats by people i played against". The Stats tab
(`crates/ui/stats/src/lib.rs`, `StatsTab`) has the summary tiles and the matchups by opposing *leader*
(`crates/model/stats/src/matchups.rs`), but nothing by *person*. Rounds imported from TCG+ already carry the opponent's
name and member number (`Round.opponent_name`, `Round.opponent_member`, `crates/model/events/src/round.rs`), so the
data is there for every imported round. Hand-made rounds get a name with item 47.
**Goal:** a new **Opponents** section on the Stats tab: each person you played, how often, your record and win rate
against them, and, on a tap, every round you played them with the leader they used.

### Behaviour
- **Who is one person:** the member number when the round has one (stable across name changes). Otherwise the name
  folded like the Stats filters fold text (`crates/model/events/src/fold.rs`: lowercase, no accents, spaces trimmed and
  collapsed). Rounds with a member number and rounds with only the same folded name are joined when that name belongs
  to exactly one member number. The shown name is the newest spelling.
- **The list:** most matches first; ties go to the better win rate, then the name. Each row shows:
  - the name;
  - the matches played (Bo3 counts as one match, as in the matchups);
  - the record "3-1";
  - the win rate;
  - the date last played.

  Rows with one match show too. The first 10 show, then "Show all (N)".
- **A tap on a row** opens it in place (no dialog): every round against that person, newest first. Each line has the
  event name and date, their leader (or "Leader to fill"), and the result. A tap on a line opens that event.
- **Filters:** the section follows the Stats filters (your leader, event type, set), like the matchups.
- **Byes and rounds with no name** are not in the section. If no round has a name: "No opponents' names yet: import
  events from TCG+ or add names to your rounds."
- **Privacy:** other people's names stay on this device. The section is **not** in share images
  (`StatsCardKind`), and names are never logged (the round's fields are already "personal data: never logged").
- Every string in en, es and gl.

### Out of scope
- A name field for hand-made rounds (item 47).
- Sharing a card with opponents' names.

### Implementation
1. `crates/model/stats/src/opponents.rs` (new): `pub struct OpponentStats { key, name, record: Record, matches: u32,
   last_played: String, rounds: Vec<OpponentRound> }` and `pub fn opponents(events: &[Event], filters: &Filters) ->
   Vec<OpponentStats>`, built from `played.rs`'s match results so Bo3 counts like the matchups. The identity rule above
   is a small pure function (`opponent_key`). Export from `lib.rs`.
2. `crates/ui/stats/src/opponents.rs` (new): `OpponentsSection`: the list, "Show all", and the in-place opening
   (remember which are open for the visit only). Add it to `StatsTab` after the matchups.
3. CSS in the stats stylesheet, reusing the matchups table's row styles so the two sections look alike.
4. Strings in `crates/model/i18n/src/locales/{en,es,gl}.rs`, sorted by key: "Opponents", "Show all ({count})",
   "Last played", the empty sentence.
5. `metadata -m` on every edited file (`-c` on the new ones); clippy, fmt and wasm check clean.

### Tests
- `crates/model/stats` unit tests:
  - joining by member number;
  - by folded name ("Alex Tester", "alex  tester", "Álex Tester" are one person);
  - not joining a name shared by two member numbers;
  - order, Bo3 counted once, byes and nameless rounds left out;
  - filters applied;
  - last played and the newest spelling.
- `crates/ui/stats` tests: the empty sentence; Show all; opening a person lists the rounds and a tap opens the event.
- Rendered (`test_rs_screens.py` or a new `test_rs_stats_opponents.py`): the section with the fake TCG+ field (fake
  names only), light and dark, 360 px and wide, three targets.

### Docs
- `docs/user-guide.md` (Stats): the Opponents section, how one person is recognised, and that names stay on the device.
- `docs/development.md`: `opponents()` and the identity rule.
- `CHANGELOG.md`: "Stats show your record against each opponent, with every round you played them".

### Done when
- [ ] The Opponents section lists each person with matches, record, win rate and last played, under the filters.
- [ ] One person across name spellings is one row; tapping shows their rounds.
- [ ] No names in share images or logs; tests green on three targets.

## 47. An opponent's name on rounds you add by hand

**Why:** after item 46. Only imported rounds have an opponent's name (`opponent_name`, set by the import). A round added
by hand has none, so the Opponents stats would show only TCG+ events. The round editor
(`RoundEditors` in `crates/ui/event/src/round_tile.rs`) has no field for it.
**Goal:** any round can carry the opponent's name, typed in the round's editor with suggestions from people you've
played. Imported rounds keep TCG+'s name, and the person can correct it.

### Behaviour
- **The round editor** gets an "Opponent's name" text field (optional, at most 120 characters, edited inline like the
  notes). Suggestions while typing come from names already stored, most played first, folded the same way as item 46,
  so "alex" offers "Alex Tester".
- **Imported rounds:** the field shows TCG+'s name with its TCG+ tag (item 41). Editing it is a user edit
  (`RoundField::OpponentName`, new) that a refresh never overwrites. The member number stays TCG+'s and isn't shown in
  the editor.
- **The round head** (item 45's layout) shows a typed name the same way as an imported one.
- **Backups** already carry `opponent_name`; check that a hand-typed name round-trips.
- Every string in en, es and gl.

### Implementation
1. `crates/model/events`: `RoundChange.opponent_name`; `RoundField::OpponentName` (`"opponent_name"`). Storage
   `write_round.rs` writes it and marks it on imported rounds. `write_imported_rounds.rs` skips a marked name.
2. `crates/ui/event`: the field in the round editor, using the text-edit pattern of the notes (`edits/text*`), plus a
   suggestions query (`distinct opponent_name ... order by count desc limit 8`).
3. Item 45's head reads `opponent_name` whatever the round's source.
4. Strings ("Opponent's name") sorted by key; `metadata -m` on every edited file.

### Tests
- Storage: a typed name saves; on an imported round it marks the field and survives a refresh.
- UI: the field, suggestions order and folding, the head shows a typed name.
- Backup round trip of a typed name.
- Rendered: the editor with the field and the suggestions, three targets.

### Docs
- `docs/user-guide.md` (Rounds): the opponent's name field and that it feeds Stats › Opponents.
- `CHANGELOG.md`: "Rounds you add by hand can carry the opponent's name, with suggestions".

### Done when
- [ ] A hand-made round with a name shows in Stats › Opponents.
- [ ] An edited imported name survives a refresh.
- [ ] Tests green on three targets.

## 48. Importing a TCG+ event you already added by hand asks to merge them

**Why:** the user, 2026-12-22: "when i add an event from tcg+ that i already added by hand you didnt notice and just added
it beside it. there should be a way you can add it". The importer looks events up only by their TCG+ id
(`EventStore::event_by_tcg_plus_id`, `crates/model/events/src/store.rs`). A hand-made event has none, so
`import_one` (`crates/platform/tcg_importer/src/importer.rs`) always calls `create_imported_event`, and the person ends
up with two copies of one event, which counts every round twice in Stats. `merge_imported_event` refuses a manual
event (`Refusal::NotFromTcgPlus`). Its round rule also keeps hand-made rounds and drops TCG+'s rounds with the same
numbers (`docs/development.md`, "Store writes": "a known, rare limit"), so linking alone wouldn't bring in TCG+'s
table, names and results.
**Goal:** importing a TCG+ event that is probably already there by hand asks, in the user's words (same day): "you
already added this event by hand, do you want to merge them?" **Merge** makes them one event with everything from both.
**Keep both** stays possible.

### Behaviour
- **Likely matches:** hand-made events (no TCG+ id) on the same date as the TCG+ event. More than one on that day:
  list them, best first. Rank by the name or notes containing the TCG+ series title or store (folded,
  `crates/model/events/src/fold.rs`), then by round count closest to TCG+'s. None that day: import as today, no
  question.
- **The question** opens inline under the row on From TCG+ (no dialog, the app's inline pattern):
  - "You already added this event by hand. Merge them?", then each candidate's name, date, leader and rounds count;
  - **Merge** (the primary button) per candidate, **Keep both** and **Cancel**;
  - a preview line per round that will change, e.g. "Round 3: yours says L, TCG+ says W; TCG+'s result will be used".
- **Merge:** the hand-made event becomes the imported one. It keeps its id, so share images, filters and the
  remembered open event still point at it. It gets the TCG+ id, and is then merged like an imported event:
  - **event fields:** what the person filled stays theirs (it counts as a user edit, so a refresh never overwrites
    it); fields they left empty take TCG+'s values (placement, players, store per item 42, set per item 36);
  - **rounds** are matched by number:
    - a hand-made round gets TCG+'s table, name and member number;
    - it takes TCG+'s result where it has none;
    - where both have a result and they differ, TCG+'s wins (the official one, as the preview said);
    - the person's leader, dice, turn order and notes stay and count as user edits;
    - the round becomes a TCG+ round, so the tags (item 41) show on TCG+'s values;
  - TCG+ rounds the event lacks are added;
  - hand-made rounds TCG+ doesn't have (an extra round typed by mistake, or a top cut TCG+ hasn't published) stay,
    marked as the person's.
- **Keep both:** imports as today (two events, on the person's own choice).
- **Undo:** after a merge, a notice "Merged into <event>" with **Undo** for the notifier's time restores the hand-made event
  as it was (a snapshot taken before the link) and drops the TCG+ id. Item 49's merge isn't a way back: Undo is.
- Every string in en, es and gl.

### Out of scope
- Events already duplicated, and Import all (item 49).

### Implementation
1. `crates/model/events/src/store.rs`: `fn candidates_for(&self, date: &str) -> Result<Vec<Event>, StoreError>`
   (hand-made events on that date) and `fn link_imported_event(&mut self, id: i64, incoming: &ImportedEvent) ->
   Result<Event, StoreError>`. In storage (`crates/platform/storage/src/write_imported.rs`, a new
   `link_imported.rs`), the link runs in one transaction:
   - set `tcg_plus_event_id` and `source`;
   - mark every event field the person filled as a user edit;
   - convert matching rounds as above, with marks for the person's fields;
   - write TCG+'s values where allowed;
   - add the missing rounds.
2. Ranking the candidates: a pure function in `crates/model/tcg_import` (`rank_candidates(&ImportedEvent, &[Event])`),
   unit-tested.
3. `crates/platform/tcg_importer/src/importer.rs`: `import_one` first maps the event, then asks the store for
   candidates. With any, it answers `Imported::NeedsChoice { candidates, preview }` instead of creating. New calls:
   `link(store, tcg_id, event_id)` and `import_new(store, tcg_id)`. Reuse the gathered event from the first call (keep
   it in the importer for the choice, so no TCG+ call is repeated).
4. The preview: a pure diff (`crates/model/tcg_import`, `link_preview(&Event, &ImportedEvent) -> Vec<Change>`), one
   entry per round whose result differs or which is added.
5. App wiring (`crates/app/timtapper/src/tcg_plus/owner.rs`, `port.rs`) and UI (`crates/ui/tcg_plus/src/rows.rs`: the
   inline question; the Undo notice through the notifier). Undo keeps the snapshot (`Event` before the link) in memory
   until the notice closes and restores it through the store (`restore_event_snapshot`, a new store call in one
   transaction).
6. Strings in en, es and gl, sorted by key. `metadata -m` on every edited file; clippy, fmt and wasm check clean.

### Tests
- Ranking: same-day only; the name and store match ranks first; ties by round count.
- Preview: differing results, added rounds, nothing to show.
- Storage link:
  - fields kept and marked;
  - empty fields filled;
  - rounds converted with marks;
  - TCG+'s result wins a conflict;
  - extra hand-made rounds kept;
  - the id unchanged;
  - a later refresh writes nothing the person had.
- Undo restores the exact snapshot (equal `Event`, no TCG+ id).
- Importer: a candidate makes `NeedsChoice` with no store write; `link` and `import_new` make no extra TCG+ calls.
- Rendered (`test_rs_tcg_plus.py`): import an event that matches a hand-made one, see the question and preview, Merge,
  see one event with tags, then Undo; Keep both; three targets, light and dark.

### Docs
- `docs/user-guide.md` (Bandai TCG+): merging with a hand-made event, what is kept, TCG+'s result winning, Undo.
- `docs/development.md` "Store writes": the link and its rules (replacing the "known, rare limit" note for linked
  events).
- `CHANGELOG.md`: "Importing a TCG+ event you already added by hand asks whether to merge it into that one instead of making a copy".

### Done when
- [ ] Importing a TCG+ event with a same-day hand-made one asks "Merge them?", previews, and merges into one event.
- [ ] Stats count the merged event once; Undo restores the hand-made one exactly.
- [ ] Tests green on three targets.

## 49. Merge duplicates already made, and Import all asks about likely ones

**Why:** after item 48. The person already has duplicate pairs from 2.6.0 (one hand-made, one imported, same event),
and Import all (`Importer::queue_unimported`, `crates/platform/tcg_importer/src/importer.rs`) would make new ones
silently, since it runs without the person watching.
**Goal:** an imported event can be merged into its hand-made twin from the event's menu, and Import all sets aside
the events that may already exist instead of copying them.

### Behaviour
- **Merge from the event:** an imported event's menu (the event screen's ⋮) gets **Merge with an event I added by
  hand…**. It lists the same-day hand-made events (item 48's ranking) inline. Picking one runs item 48's link with the
  imported event's stored data, then deletes the imported copy, in one transaction. The hand-made event keeps its id.
  The same preview and Undo as item 48 (Undo brings back both events as they were).
- **On the Events list**, an imported event and a hand-made event on the same day show a small "Possible duplicate"
  tag on both cards. Tapping the tag opens the imported one's merge. The tag goes when they are merged, or with
  "Not the same" in the merge list, which remembers the pair (a settings entry of the two ids).
- **Import all:** an event with a same-day hand-made candidate is not imported. It is left in a "Check these" group at
  the top of From TCG+, each with item 48's question. The run's progress line counts them ("3 to check").
- Every string in en, es and gl.

### Implementation
1. Storage: `merge_into_manual(imported_id, manual_id)`, built on item 48's `link_imported_event` from the stored
   imported event, plus the delete, in one transaction. The snapshot for Undo covers both events.
2. `crates/ui/event`: the menu entry and the inline list. `crates/ui/events`: the tag (a same-day pair query, ignoring
   remembered "not the same" pairs).
3. Importer: `queue_unimported` keeps candidates' ids in a separate `to_check` list (saved like the queue), and
   `RunView` gains the count. From TCG+ shows the group.
4. Strings sorted by key; `metadata -m` on every edited file.

### Tests
- Storage: merge an existing pair (one event left, with the hand-made id, rounds converted, the copy deleted); Undo
  brings both back.
- Tag: shown for a same-day pair, not after "Not the same", not after a merge.
- Import all: a candidate goes to `to_check`, not into the store; the count shows.
- Rendered: the menu merge, the tag, the "Check these" group; three targets.

### Docs
- `docs/user-guide.md`: merging duplicates and the Import all check.
- `CHANGELOG.md`: "Merge an imported event into the one you added by hand; Import all sets aside events you may
  already have".

### Done when
- [ ] A 2.6.0 duplicate pair can be merged into one event from either card.
- [ ] Import all creates no duplicates of same-day hand-made events; they wait in "Check these".
- [ ] Tests green on three targets.

## 50. The leader filter opens the leader picker

**Why:** the user, 2026-12-22: "on stats when choosing leader i need to have a picker like we have in events not that ugly
list". The "Your leader" filter on Stats and on Events (`LeaderField` in `crates/ui/shared/src/filters.rs`, used by
`FilterDropdowns` in `crates/ui/stats/src/lib.rs` and `crates/ui/events/src/list.rs`) is a native `<select>`: a plain
text list of leader names. An event's leader is picked with the leader picker sheet instead (`LeaderPickerSheet`,
`crates/ui/shared/src/leader_picker/`), with portraits, colours, set and search. Item 51 themes the other dropdowns.
**Goal:** tapping "Your leader" in the filters opens the same picker sheet, limited to the leaders you've played, with
an "All leaders" choice at the top.

### Behaviour
- **The field** looks as today (label, the picked leader's portrait or the groups icon, and the name or "All
  leaders"), but it is a button. A tap opens the picker sheet titled "Your leader".
- **In the sheet:** only the leaders you have events with (`own_leaders(&events)`, plus the picked one if it has no
  events any more, like `with_picked` does now), with the sheet's search, colour chips and set as usual. A first row
  "All leaders" clears the filter.
- **Picking** sets the filter (remembered as today, `remember_filters`) and closes the sheet; dismissing changes
  nothing.
- **Remembered picker state:** the filter sheet shares the picker's remembered colours and set (one picker, one
  memory). Its search follows item 38's rule (empty after a pick).
- **Keyboard:** the field is focusable and opens on Enter or Space; the sheet's keyboard use is unchanged.

### Out of scope
- The event type and set filters (item 51 themes them).

### Implementation
1. `crates/ui/shared/src/leader_picker.rs`: `PickRequest` gets `only: Option<Vec<String>>` (codes to offer) and
   `all_choice: Option<String>` (the label of an "all" row). `on_pick` gets an `Option<Leader>`: `None` for the "all"
   row. Grep every `PickRequest` and `on_pick` user (the event's leader, the round's opponent, new event) and pass
   `None` and `None`. Map their `on_pick` so nothing else changes.
2. `crates/ui/shared/src/leader_picker/sheet.rs` (`PickerBody`, `catalogue`): filter the catalogue by `only`, and render
   the "all" row first when asked.
3. `crates/ui/shared/src/filters.rs`, `LeaderField`: replace the `select` with a button that calls `use_picker()`
   with the request above, and calls `on_change` from `on_pick`.
4. CSS: the field-as-button keeps the `.field.dense` look (no button chrome), plus a chevron icon at the end.
5. `metadata -m` on every edited file; clippy, fmt and wasm check clean.

### Tests
- `crates/ui/shared/tests`: the filter sheet offers only played leaders plus the picked one; "All leaders" clears the
  filter; a pick sets and remembers it; a dismissal changes nothing; the other picker uses are unchanged (their
  existing tests pass).
- Rendered: Stats and Events filter opening the sheet, light and dark, three targets; redraw the `events-filters-*`
  and stats baselines and look at them.

### Docs
- `docs/user-guide.md` (Stats, Events filters): the leader filter opens the picker.
- `CHANGELOG.md`: "The leader filter on Stats and Events opens the leader picker".

### Done when
- [ ] Tapping "Your leader" in a filter opens the picker with only your leaders and "All leaders".
- [ ] Picking filters; tests green on three targets.

## 51. Themed dropdowns everywhere instead of the system's lists

**Why:** the user, 2026-12-22: "also those lists are not following the theme btw". The dropdowns are native `<select>`
elements:
- the filters' event type and set (`crates/ui/shared/src/filters.rs`);
- the event's type and set (`crates/ui/event/src/header.rs`, `crates/ui/event/src/header/format.rs`);
- Settings › Look (`crates/ui/settings/src/look.rs`);
- the picker's set (`crates/ui/shared/src/leader_picker/controls.rs`).

Their open list is drawn by the system: on Windows WebView2 a plain light or dark popup that ignores the app's palettes
(`crates/ui/shared/src/theme.rs` sets only `color-scheme`), on Android a system dialog in the system's theme. So a
list never matches the app's colours, and in some palettes it clashes. Item 50 replaces the leader filter with the
picker; this item covers every other list.
**Goal:** every dropdown opens the app's own list, in the app's colours and fonts, on every target, with the same keyboard
and screen-reader behaviour as a native one.

### Behaviour
- **One shared component, `Dropdown`:** the closed field looks as today (label, value, chevron).
  - **Wide screens:** opening shows a themed list right under the field (a popover of `--surface-high`, the
    `.card` radius, a shadow, the selected row marked with a check).
  - **Under 600 px:** the same list opens as a bottom sheet like the leader picker's, so it fits phones.
- **Keyboard:** Enter, Space or Alt+Down opens; Up and Down move; Home and End; typing a letter jumps to the next row
  starting with it; Enter picks; Escape closes and puts the focus back on the field. Android back closes it too.
- **Screen readers:** `role="combobox"` on the field with `aria-expanded`, `role="listbox"` and `role="option"` with
  `aria-selected` on the list (the WAI-ARIA select-only combobox pattern).
- **Outside tap or scroll** closes it without a change.
- **Every place** listed above uses it; no native `<select>` is left in `crates/ui` (a test greps for it).
- Light and dark, and every palette.

### Out of scope
- The leader filter (item 50).

### Implementation
1. `crates/ui/shared/src/dropdown.rs` (new): `Dropdown { label, value, options: Vec<(String, String)>, on_change,
   testid }`. The sheet form reuses the picker's sheet scaffolding (`overlay.rs`), and the popover is positioned under
   the field (CSS anchoring with a fallback to `position: fixed` from the field's rect via `document::eval`, whichever
   works on WebView2, Android WebView and Edge: check all three).
2. Replace each `select` in the files listed in Why with `Dropdown`, keeping their `data-testid`s on the field, so the
   rendered tests find them. Update the tests that set a select's value to tap the field and an option instead.
3. CSS in `crates/ui/shared/assets/shared.css`: `.dropdown-list`, `.dropdown-option[aria-selected=true]`, hover only
   under `@media (hover: hover)`.
4. A test that no `select {` remains in `crates/ui/**/src`.
5. `metadata -m` on every edited file (`-c` on new ones); clippy, fmt and wasm check clean.

### Tests
- `crates/ui/shared/tests`: open, move, pick, Escape, type-ahead, outside tap; the ARIA attributes.
- Each replaced place: its existing behaviour tests pass with the new interaction.
- Rendered: an open list on Windows, web and Android, in light, dark and one coloured palette (Nord dark), wide and
  360 px; redraw every baseline with a closed field that changed and look at each.

### Docs
- `docs/development.md`: `Dropdown` and the no-native-select rule.
- `CHANGELOG.md`: "Every dropdown list follows the app's theme and colours".

### Done when
- [ ] No native select left; every list opens in the app's colours on all three targets.
- [ ] Keyboard and screen reader work as listed; tests green.

## 52. Today's TCG+ events are imported and followed by themselves

**Why:** the user, 2026-12-22: "also, what about live events, not only past ones, what do we do there?". In 2.6.0 the
live follow-up runs only when the person has imported the event by hand (From TCG+ › Import) **and** keeps that
event's screen open. `LiveWatch` (`crates/ui/tcg_plus/src/live.rs`) is mounted by the event screen and checks every
`LIVE_EVERY` (3 min) only while `running_today`. On an event day, the person has to remember to import and to leave
the screen open, or they get no pairing or end notices. The user's first ask for the TCG+ link was that "events
automatically being able to be added". Do this after items 34 (urgent calls aren't stuck behind a run) and 41 (dice
don't freeze results), which a live event needs. Item 31 (checking at a real event) is best done with this in place.
**Goal:** on an event day, with Timtapper open anywhere (any screen, or in the background on Windows), the person's
entered TCG+ events for today are imported by themselves and followed every three minutes until they end. Pairings
and the end come as notices, as today.

### Behaviour
- **Finding today's events:** while signed in, at start-up and then every 15 minutes, the app reads TCG+'s entered
  events (tab 1, `EventTab::Entered`, one page, which is the first call of the listing). Any event whose start is today
  (local day) and isn't stored is imported. One that may duplicate a hand-made event is not imported but asked about,
  with a notice "Your TCG+ event today may already be here: merge?" (item 48's question).
- **Following:** every stored TCG+ event running today is checked every `LIVE_EVERY` by an app-level watcher, whatever
  screen is open. The event screen's `LiveWatch` stops checking itself. It shows the same state, so there is never a
  second check of the same event.
- **Notices:** as today (paired with table and opponent; ended with your finish), in the app, and as system
  notifications with live notices on when the app isn't in front. Each round's notice is posted once, even after a
  restart (remember the last round announced per event in settings).
- **Ends:** when TCG+ has the final results (item 40 finishes the event), following stops.
- **Android:** the watcher runs while the app process lives. When Android stops the app in the background, notices
  stop until the app is opened again. Say so in Settings › Bandai TCG+ ("Keep Timtapper open during an event for live
  notices"). A foreground service isn't part of this item (it needs a persistent notification and a permission; a
  later idea if the user wants it).
- **Windows:** the app minimised or behind other windows keeps following.
- **Pacing:** every call goes through the owner and its pacer, as the urgent lane (item 34). A 15-minute check makes
  one call; each followed event makes its usual refresh calls.
- **Signed out or expired:** nothing runs. An expiry shows the usual "sign in again" line once.

### Out of scope
- A foreground service for Android.
- Entering results on TCG+ (Timtapper only reads).

### Implementation
1. `crates/app/timtapper/src/tcg_plus/live.rs`: an app-level `LiveFollower` started with the owner (`setup.rs`). It
   holds a timer for the 15-minute entered-events check and one per followed event, every `LIVE_EVERY`. It is built
   from the existing `watch`/`post` logic moved out of `crates/ui/tcg_plus/src/live.rs`.
2. `crates/platform/tcg_importer`: `entered_today(tcg, today) -> Vec<EventSummary>` (one page of tab 1, filtered by
   local day).
3. Auto-import through the owner's `ImportOne` with item 48's candidate check. A candidate posts the merge question as
   a notice whose action opens From TCG+ at that row.
4. `crates/ui/tcg_plus/src/live.rs`: the event screen reads the follower's state (last check time, "Following live")
   instead of running its own timer.
5. Persist the last announced round per event (settings key `tcg_plus_announced`, a small JSON map pruned to the last
   10 events).
6. Strings: "Following live", the Android sentence, the merge notice; in en, es and gl, sorted by key.
7. `metadata -m` on every edited file; clippy, fmt and wasm check clean.

### Tests
- Owner/follower tests with the fake TCG+ and a fake clock:
  - an entered event today is imported at start-up;
  - one tomorrow isn't;
  - a stored running event is checked every three minutes with no event screen open;
  - the check stops when it finishes;
  - a round is announced once across a restart;
  - a same-day hand-made candidate gives the merge notice, not an import.
- The event screen shows "Following live" and starts no timer of its own (no extra calls).
- Rendered (`test_rs_tcg_plus_live.py`): with the app on the Stats tab, the fake pairs round 1 and the notice appears;
  Windows, web (no system notice), Android.

### Docs
- `docs/user-guide.md` (Bandai TCG+): today's events are imported and followed by themselves; keep the app open on
  Android.
- `docs/development.md`: the follower, its timers and its calls.
- `CHANGELOG.md`: "On an event day, your TCG+ events are imported and followed by themselves, with notices for each
  pairing and your finish, from any screen".

### Done when
- [ ] With the app open on any screen, an entered event today is imported and its pairings are announced.
- [ ] No duplicate checks; notices once each; follows stop at the end.
- [ ] Tests green on three targets.

## 53. Short, specific names for imported events

**Why:** the user, 2026-12-22: "the event names need to be improved cuz for example they are too generic and you never
need to put the date or the card game name, we already know all of those things. neither the type of event cuz we know
that too on the listing". An imported event's name is TCG+'s series title as it comes (`name_of` in
`crates/model/tcg_import/src/map.rs`: the series title, else the store, else `TCG+ event <id>`). TCG+'s titles repeat
what every card already shows: the game ("ONE PIECE CARD GAME"), the event type ("Store Treasure Cup", "Regional"),
and the month or date. The list then reads as a column of near-identical long names. The card already shows the type
tag, the date, and the store (item 42).
**Goal:** an imported event's name is only what tells it apart: what's left of the title once the game, type and
date are removed (a city, a special edition), else the store's name. The From TCG+ list uses the same short names.

### Behaviour
- **Removed from the title,** case-insensitively and as whole words:
  - the game's name in any form TCG+ uses ("ONE PIECE CARD GAME", "ONE PIECE", "OPCG", "Card Game");
  - the event type's phrase that `type_key_of` matched (`RULES` in `crates/model/tcg_import/src/title.rs`), plus its
    plural;
  - dates (month names and abbreviations in en, es, ja romaji if seen; years 20xx; day/month numbers like `12/20`);
  - set codes (`OP18`, `ST37`; the set is its own field, item 36);
  - ordinal noise ("Vol.", "#3" when what's left is only that);
  - brackets and separators left empty or dangling (`【】`, `()`, `-`, `|`, `/`, `:`), with spaces collapsed.
- **What's left** with at least 3 letters is the name, in TCG+'s own capitals (e.g. "Regional Madrid December 2026"
  gives "Madrid").
- **Nothing left:** the store's name (TCG+'s organiser) is the name. The card then doesn't repeat the store line under
  it (item 42's line hides when equal to the name).
- **No store either:** the type's label in the app's language ("Store Treasure Cup"), so the name is never empty
  (the event name is required). The tag then repeats it, which is acceptable for this rare case.
- **Existing imported events** are renamed on their next refresh, or by a one-time pass at start-up, only where the name
  is still TCG+'s (no `EventField::Name` user edit). A name the person typed is never touched.
- **From TCG+ list rows** show the same short name (computed from the listing's series title and organiser).
- At most 120 characters, as now.

### Out of scope
- Hand-made events' suggested names ("Local #3" from `crates/model/events/src/naming.rs`): the user spoke of imported
  names, and hand-made names are typed by the person. A separate item if they want those changed too.

### Implementation
1. Collect real titles: the app's From TCG+ list already has the user's 354 past events. Read the distinct series
   titles once from it on the user's account (one listing, paced, read-only, direct connection as allowed for TCG+).
   Keep them only in the scratchpad, and delete after. Derive the patterns from them and note the patterns (not the
   titles) in `docs/development.md`.
2. `crates/model/tcg_import/src/title.rs`: `pub fn short_name(series_title, organizer, type_label) -> String`
   implementing the rules, with the word lists as constants. A pure function; reuse `starts_a_word`.
3. `crates/model/tcg_import/src/map.rs`: `name_of` uses `short_name`. The type label comes from `EventType`'s
   English label (stored names don't change with the language; the screen shows the name as stored).
4. `crates/platform/tcg_importer/src/list.rs` / `crates/app/timtapper/src/tcg_plus/rows.rs`: the listing rows use
   `short_name` too.
5. The start-up pass beside item 36's set backfill (`crates/app/timtapper/src/tcg_plus/setup.rs`): rename imported
   events whose name equals the old rule's result (`series_title` as stored is not kept, so compare with the old
   `name_of` on the refreshed data, or just rename on the next refresh if the old title isn't available; prefer the
   refresh, which needs no stored title) and that have no Name user edit.
6. `metadata -m` on every edited file.

### Tests
- `title.rs` unit tests from anonymised versions of the collected titles: each pattern class removed; a city kept;
  nothing left gives the store; no store gives the type label; Japanese brackets cleaned; never empty; 120-char cap;
  "International" not cut by "national".
- Map test: the name follows the rules. Refresh test: a TCG+-named event gets the short name; a user-named one keeps
  its name.
- Rendered: the From TCG+ list and the Events list with short names; three targets.

### Docs
- `docs/development.md` "Importing TCG+ events": the **Name** rule replaced by the short-name rule and its patterns.
- `CHANGELOG.md`: "Imported events get short names without the game, the type or the date, which the card already
  shows".

### Done when
- [ ] Imported names carry no game name, type or date; generic ones become the store's name.
- [ ] Names the person typed are untouched; tests green on three targets.

## 54. The leader's card code on the Events list cards

**Why:** the user, 2026-12-22: "and on that list we have leader icon and leader name but i also want leader code". An
Events list card (`crates/ui/events/src/tile.rs`: `LeaderPortrait` 56 px and `LeaderLine`, `span.tile-leader`) shows
the leader's face and name ("Monkey.D.Luffy"), but not the card code. Several leaders share a name (many Luffys), so
the name alone doesn't say which one; the code (`OP05-060`) does.
**Goal:** the card's leader line reads "Monkey.D.Luffy · OP05-060", with the code in a quieter style.

### Behaviour
- After the name: " · " and the code (`Leader.code`) in the caption's muted colour and a tabular/monospace-like
  figure style if the app has one (the same look codes have in the leader picker's rows), never wrapping onto its own
  line on its own.
- **Narrow (360 px):** the name gets the ellipsis first; the code stays whole (`flex-shrink: 0`).
- **No leader chosen:** unchanged ("No leader chosen"). **A leader not in the catalogue** (`leader_of` stand-in): the
  code still shows, since it is what's stored.
- Screen readers read "Monkey.D.Luffy, OP05-060".

### Implementation
1. `crates/ui/events/src/tile.rs`: pass the code with the name (`leader.as_ref().map(|l| (l.name.clone(),
   l.code.clone()))`). `LeaderLine` renders the name span and a `span.tile-leader-code`.
2. `crates/ui/events/assets/events.css`: `.tile-leader` as a flex row with `min-width: 0`; the name with ellipsis;
   `.tile-leader-code` muted, `flex-shrink: 0`, the picker's code style.
3. `metadata -m` on both files.

### Tests
- `crates/ui/events` tests: the card shows the code after the name; a stand-in leader shows its code; no leader is
  unchanged.
- Rendered: redraw the `events-*` baselines (three targets, light and dark, narrow) and look at each. A long name cuts
  before the code.

### Docs
- `CHANGELOG.md`: "Event cards show the leader's card code beside the name".

### Done when
- [ ] Each card shows name · code, and the code is never cut at 360 px.
- [ ] Baselines redrawn and looked at on three targets.

## 55. Upcoming TCG+ events near your stores

**Why:** the user, 2026-12-22: "in fact, you should allow users to register to events, like another app does".
Entering an event (item 56) first needs a way to find it. From TCG+ lists only the person's own events (entered and
past). The user's other app, another_app, finds them with TCG+'s public event search, the one the TCG+ website uses,
which needs no account: `GET https://api.bandai-tcg-plus.com/api/user/event/list?game_title_id=4&current_lat=<lat>
&current_lng=<lng>&start_date=<YYYY-MM-DD>&end_date=<YYYY-MM-DD>&limit=<n>&order=1&distance=<km>&offset=<n>`, answering
`{"success": {"event_list": [...], "total": N}}`. Each event has `start_datetime` (local wall time) and `timezone`,
`apply_start_datetime`, `event_place_geo` `{"x": lat, "y": lng}` (`place_geo` as fallback), `entryFee` as text
("7.000") with `entry_fee_currency_code`, `is_arriving_first` (false means a lottery) and `is_capacity_hidden`.
Online events have no venue. Read another_app's `crates/platform/tcg-plus/src/parser.rs` and `source.rs` (the user's
own code, reusable). It must not be named in this public repo.
**Goal:** a new **Upcoming** tab on From TCG+ lists the One Piece events of the coming weeks around the stores the
person plays at: date, store, type, fee, places taken, and whether entry is open, first-come or lottery.

### Behaviour
- **Where to search:** the stores of the person's own TCG+ events. Their coordinates come from each past event's
  details (`event/{id}`'s `event_place_geo`, already fetched by imports; keep them per store). The default centre is the
  most-played store; Settings › Bandai TCG+ offers "Search around" (a list of those stores) and a radius (5, 10, 25 or
  50 km, default 25). No device location and no geocoding service, so no new third party and no location permission.
- **What shows:** events from today to 4 weeks ahead, soonest first. Each row shows date and time (in the event's
  timezone), short name (item 53's rule), store, type tag, fee ("7,00 €" formatted by the app's locale), places
  ("12/32", or nothing when `is_capacity_hidden`), and a state chip: "Entry opens <date time>", "Open", "Lottery",
  "Full", or "Entered" when it is in the person's entered list.
- **Paging and pacing:** pages through the client's pacer (item 34's lanes, background). The list is kept like item 35's
  and refreshed on open.
- **Nothing found:** "No events in the next 4 weeks within 25 km of <store>." with the radius setting a tap away.
- **Privacy:** the search's coordinates are a store's, not the person's. Still, the query string is never logged
  (log counts only), as in another_app.

### Out of scope
- Entering (item 56). Notifications of new events.

### Implementation
1. `crates/platform/tcg_plus`: `search_events(EventSearch { lat, lng, from, to, km }, Page)` and its answer type
   (`answers/event_list.rs`), ported from another_app's parser, with fixtures from an anonymised real answer (one live
   public search, paced, saved only in the scratchpad).
2. Store coordinates: the import keeps `event_place_geo` per store. Use item 42's store field plus a small
   `store_place` table (store name, lat, lng, last seen) in the next schema revision. Fill it on import and refresh.
3. App wiring (`owner.rs` background lane; `port.rs`) and the UI tab in `crates/ui/tcg_plus/src/screen.rs` (tabs: Mine,
   Upcoming), the settings in Settings › Bandai TCG+ (item 33's card).
4. Strings in en, es and gl, sorted by key; `metadata -m` on every edited file.

### Tests
- Parser unit tests (from the anonymised fixture): fee text and currency, timezone, a lottery, a hidden capacity, an
  online event skipped, a bad item skipped with a warning.
- Query: built from the setting; never logged (a log-capture test).
- Owner tests with the fake TCG+: paging, kept list, entered events marked.
- Rendered: the Upcoming tab with the fake's events, three targets, light and dark.

### Docs
- `docs/user-guide.md` (Bandai TCG+): Upcoming, Search around, the radius.
- `docs/development.md`: the search call and the store places.
- `PRIVACY.md`: the search sends a store's coordinates to TCG+.
- `CHANGELOG.md`: "From TCG+ shows upcoming events around your stores".

### Done when
- [ ] Upcoming lists the next 4 weeks' events around the chosen store, with fee, places and entry state.
- [ ] Tests green on three targets.

## 56. Enter and withdraw TCG+ events from Timtapper

**Why:** the user, 2026-12-22: "in fact, you should allow users to register to events, like another app does". After
item 55 (finding events). Timtapper has only ever read from TCG+. The app, README.md line 58, docs/user-guide.md
("It only reads") and Settings all say so. Entering an event is a write on the person's own account, which they now
ask for. another_app does it with the calls TCG+'s own website makes (its `crates/platform/tcg-plus/src/account.rs`
and `account/*.rs`; reusable, but never named in this repo):
- `GET /api/user/event/{id}` and `GET /api/user/event/{id}/before_application_questionnaire`: the entry conditions
  and the questions asked before entering;
- `POST /api/user/event/apply/{id}` with `{"questionnaire_items": [{"id", "answer", "title"}...]}` sorted by id: entered
  (`team_status` "alternate winning" means the waiting list), or a refusal (`not_registered_address`, new terms,
  already entered, an entry in another event within two hours). A refusal comes as `{"error": {"code": 400,
  "validations": {...}}}`, each `"messageCode|{json}"`, turned into words (another_app `refusals.rs`);
- `DELETE /api/user/{id}/register`: withdrawn. It needs `X-Accept-Version: v1` since October 2026, else 404 "no
  route". Try the entry's own `id` from the entered list first, then the event's id. Never use an id that belongs to
  another entry. When neither has a route, open the TCG+ page in the sign-in window to withdraw there, then re-read
  the entered list;
- writes are sent once and one at a time, never retried by themselves.

**Goal:** on an Upcoming event (item 55), or an entered one, the person can **Enter** (answering TCG+'s questions
in the app) and **Withdraw**, with TCG+'s answer in plain words.

### Behaviour
- **Enter:** the row's **Enter** opens an inline panel (no dialog). It shows the fee and when the event starts, then
  TCG+'s questions (choice, several choices, text: the types another_app supports). Then **Enter this event**, the
  primary button. Unknown question types or follow-up questions (`sub_questions`) say "Answer this event's questions
  on TCG+" and open the event's TCG+ page in the sign-in window. Afterwards, the entered list is re-read.
- **Results in words:** "You're in", "You're on the waiting list", or the refusal's sentence (all three languages).
  A refusal for new terms names the fix ("Accept TCG+'s new terms on the TCG+ page") with the page a tap away.
- **Withdraw:** **Withdraw** with an inline "Withdraw from <event>?" confirm, since it can lose a place. The fallback
  is the TCG+ page as described.
- **Entered events** show "Entered" or "Waiting list" in Upcoming and Mine. Item 52 then imports and follows them on
  the day.
- **Wording:** every "only reads" sentence changes to say Timtapper reads your events and enters or withdraws only when
  you tap Enter or Withdraw (Settings, README, user guide, PRIVACY).
- **Logging:** the outcome and the event id, never answers or tokens (answers are counted).

### Out of scope
- Automatic entry at the second registration opens (another_app's armed entries): a later idea if wanted.
- Entering for other players.

### Implementation
1. `crates/platform/tcg_plus`: `conditions`, `questionnaire`, `apply(id, answers)`, `withdraw(entry_id, event_id)`, and
   the refusal parsing, ported from another_app with its tests. Writes bypass the read retries and go through the
   pacer once.
2. The sign-in window crate (`crates/platform/tcg_plus_session`): `visit(url)` opens an authenticated TCG+ page and
   hands back a renewed token if the page refreshed it (another_app's `cancel_on_site`).
3. App wiring (urgent lane, item 34) and UI: the panel in `crates/ui/tcg_plus/src/rows.rs` (or a new `entry_panel.rs`),
   the withdraw confirm.
4. Wording changes in `crates/model/i18n/src/locales/{en,es,gl}.rs`, README.md, docs/user-guide.md, PRIVACY.md.
5. `metadata -m` on every edited file; clippy, fmt and wasm check clean.

### Tests
- Unit: request bodies (answers sorted, each type's shape), refusal codes to words, the withdraw id choice (never
  another entry's id).
- Owner tests with the fake TCG+ (`tests/rendered_rust/fake_tcg_plus.py` gains apply/withdraw/questionnaire routes and
  their refusals): entered, waiting list, new-terms refusal, withdraw with 404 fallback.
- Rendered: enter with a questionnaire, see "You're in"; withdraw with confirm; three targets, light and dark.
- No live write test on the user's account. The user tries one real entry themselves, and that check is written into
  `docs/development.md` with its date.

### Docs
- `docs/user-guide.md` (Bandai TCG+): entering, the questions, waiting list, withdrawing.
- `docs/development.md`: the write calls, their rules, and that writes are never retried.
- `PRIVACY.md` and `README.md`: the new wording.
- `CHANGELOG.md`: "Enter and withdraw TCG+ events from Timtapper, with TCG+'s questions answered in the app".

### Done when
- [ ] Enter and Withdraw work against the fake, with every outcome in words.
- [ ] The read-only wording is gone everywhere; tests green on three targets.
- [ ] The user has entered one real event through the app (recorded in docs).
