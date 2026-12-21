<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 17:36:52.145973
+ Revised: 	2026/12/21 14:45:23.524910
-->

# TODO

The planned work. Each item is self-contained: reading it alone is enough to
implement it fully, without asking anything. Work top to bottom unless an item
says otherwise. Ideas not planned yet live in `BACKLOG.md`.

| To do | Backlog |
|:-----:|:-------:|
| **8** | **2** |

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

**Decided with the user (2026-12-21):** Bandai refuses Tor: `api.bandai-tcg-plus.com` answers a plain nginx 403 to
every call from a Tor exit, reads included. The user chose direct calls for their own account, **read-only, one at
a time, a pause between calls** (bursts trip the same 403 firewall). The app should still offer a proxy setting.

**Asked by the user (2026-12-21):** sign in with the TCG+ account; events added automatically with the right
data (type, store, date, participants, rounds and opponents, record, rank, tiebreakers); everything automatic
except what TCG+ can't know; manual adding kept; each event, round and field shows whether it was **entered by
hand or gathered from TCG+**; the simulator tells, mid-event, the best finish still reachable ("can I still make
top 64 / the top cut?").

**Opponents' leaders (researched 2026-12-21):** TCG+ never gives them (standings and history carry names and
member numbers only), and no official Bandai source lists a player's leader for an event. Limitless
(`onepiece.limitlesstcg.com`, data "by The Egman") publishes only the top 8–32 of some big events, matched on
names only; not used. So opponents' leaders stay the player's to pick, prompted as "leader to fill" on imported
rounds. The player's **own** leader is automatic at events with deck registration (Regionals and up: the
registered deck's leader), the player's to pick elsewhere.

### Behaviour
- Settings › Bandai TCG+: sign in (a sign-in window on TCG+'s site: Windows and Android; the web build hides the
  section), shows the player name and member number, sign out. The token is kept in the platform's secret store
  (Windows Credential Manager, Android Keystore), never in logs, never in a backup.
- Events › "From TCG+": the player's TCG+ events (entered and past), each marked already imported or not; import
  one, or "Import all" as a slow, resumable background run (one call at a time, a pause between, stops at the first
  refusal: 403 / 429 / signed out) with its progress shown. Never a bulk import on sign-in by itself.
- An imported event gets: name (series title), event type (mapped from the series), date, store, player count,
  placement, dropped, own leader where registered, each round (Swiss / top cut / bye, result, table, opponent's name
  and member number), and the final standings table (every player's rank, name, member number, record, match points,
  OMW / OGW / OOMW). The die, turn order and opponents' leaders stay the player's.
- Provenance: every event and round carries where it came from (by hand / TCG+); every field the user changes on an
  imported event or round is marked as the user's, and a refresh never overwrites it. The event screen marks TCG+
  data with a small TCG+ tag and the user's own with nothing, and says when it was last refreshed.
- "Refresh from TCG+" on a linked event, and on a running event an automatic refresh every few minutes while the
  event screen is open: new rounds, results, standings (each round's standings table saved as it comes, since TCG+
  only gives the latest). Notifications ("Round 3 is paired: table 12 vs. <name>", "The event has ended: you finished
  #5") while the app runs.
- Simulator: from the record so far, the rounds left and the field (from TCG+'s live standings on a linked event,
  else the field size and the manual's Swiss/top-cut table), the **best and worst finish still possible** and the
  likely one, and whether the top cut or a prize threshold (top 64 …) is still reachable; then the top cut's rounds
  as single elimination ("win 3 in a row from #8 to take it").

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
   **Confirmed signed in on 2026-12-21** against the user's real past events (a 4-round Swiss store event and a
   10-round Regional). Every call sends `X-Authentication: <token>` and `X-Accept-Version: v1`; One Piece (English)
   is `game_title_id=4`:
   - `my/event?selected_tab=3&game_title_id=4&past_event_display_flg=1&limit&offset` → `events[]`, `total`: the
     player's past events, newest first (`id`, `start_datetime`, `timezone`, `event_series_title`,
     `organizer_name`, `team_count`, `team_status_id`, …). **Without `past_event_display_flg=1` every tab answers
     total 0.** Tabs: 1 = applied, 2 = lottery results (Japan only), 3 = history.
   - `event/{eventId}` → `event`: the event type and setting (`event_series_title`, `event_series_type`,
     `event_format`, `game_format_ids`, `entry_type`, `max_join_count`, `entry_fee` + `entry_fee_currency_code`,
     `organizer_name`, `start_datetime`, `timezone`), plus `count_applicants`.
   - `event/{eventId}/history` → `user`, `event`, `rounds[]`: per round `round_no`, `table_no`, `win_count`,
     `lose_count`, `draw_count`, `match_point`, `is_win`, `is_both_win`, `is_both_lose`, `is_win_ascendance`,
     `opponent_users[]` (`player_name`, `membership_number`, `image_url`), `is_user_data_hidden`.
   - `event/{eventId}/standing` → `event.rankings[]` (`rank`, `display_name`, W/L/D counts, `match_point`,
     `game_win_percentage`, `opp_match_win_percentage`, `opp_game_win_percentage`,
     `opp_opp_match_win_percentage`, `users[]` with `player_name` + `membership_number`, `is_own_team`,
     `users_count`, `is_user_data_hidden`), `event.round_no` (rounds played), and the flags `is_best_of_one`,
     `only_swiss`, `only_bracket_single`, `is_battle_royale`, `use_percentage`. Counts and percentages come as
     strings ("4", "58.3%").
     The standings have no round parameter: a finished event shows its final table only, and a running one
     presumably the table after its last finished round (to confirm live). A table per round therefore means
     saving each one while the event runs, since TCG+ doesn't give a past event's rounds for every player.
     Tiebreakers, checked against two real best-of-one Swiss tables (2026-12-21: 23 players / 4 rounds, and
     1280 players / 10 rounds): **the order is match points, then OMW %, then OOMW %**. That order puts every
     adjacent pair of the 1280-player table in order (0 out of order); match points, OMW, OGW, OOMW leaves 190
     out of order, so OGW doesn't decide the order in best-of-one. OMW = the mean of each opponent's
     match-win rate, **each floored at 33 %** (the floor reproduces 58.3 % on the small table; a player with no
     matches shows 33 %). OGW = the opponents' game-win rates, not floored (56.3 %), shown but not used to
     order. OOMW = the mean of the opponents' OMW (62.4 %).
   - Decks: `event/deck/{eventId}` → `registered_deck` (`url_code`, `deck_name`, `is_publish`) for events with
     deck registration (Regionals and up); `deck/recipe?url_code=…&game_title_id=4` → `extra_deck` holds the
     **leader** (`card_number`, e.g. `ST10-002`, `type` "Leader"), so the player's own leader is known there.
     The standings and results carry no opponent deck (`users[]`: `player_name`, `membership_number`,
     `public_id`, `image_url`), so opponents' leaders stay the player's to enter.
   - `ranking/event_result/{eventId}` → `event`, `rankings[]` of `{rank, users[]}`: the final placings.
   - `my/event/{eventId}` → `event`, `team`, `rankings`, deck-registration flags.
   - `profile` → `player_name`, `membership_number`, `country_id`, `user_game_title`.
   - `ranking/seasons?game_title_id=4` → no seasons for One Piece English, so there's no season ranking to read.
   - Standings, history and results answer 400 `match_not_found` (`ECEventStanding001`, `ECPairing001`) for
     events the player didn't play: only the player's own events can be read. `pairing/{eventId}` is the live
     round only (400 once the event is over), so its fields still need a real event.
   - Battle royale events use `event/{eventId}/history/battle_royale` and `pairing/battle_royale/{eventId}`.
2. Calls go direct, read-only, one at a time with a pause (decided 2026-12-21, above), with an optional proxy.
3. **Schema 0007** (one migration, with TODO 48's checks folded in): `event.source` (`manual` / `tcg_plus`),
   `event.tcg_plus_event_id` (unique, the dedup key), `event.refreshed_at`, `match.source`, `match.table_no`,
   `match.opponent_name`, `match.opponent_member`, an opponent leader that may be empty on a non-bye round
   ("leader to fill"), a `user_set` mark per field the user changed (a table `user_edit(entity, id, field)`, BCNF),
   and `standing(event_id, round_no, rank, player_name, member, wins, losses, draws, points, omw, ogw, oomw,
   is_self)`. Backups carry all of it (a new backup version; old ones still read); the `python-0006` fixture
   test migrates. Stats: an unknown leader counts in records, not in matchups.
4. **Client** (`crates/platform/tcg_plus`): past events (`selected_tab=3`, `past_event_display_flg=1`), event
   details, history, standings with tiebreakers, results, registered deck → leader, profile, token refresh; a
   pacer (one call at a time, ≥ 2 s apart, stop on 403 / 429); recorded anonymised answers as fixtures.
5. **Mapping** (model, pure): TCG+ answers → event + rounds + standings; draws and both-lose → losses (no
   draws); merge into an existing event without touching `user_set` fields. Series title → event type,
   case-insensitive, first match wins, from the 30-odd title shapes of 354 real European past events
   (2026-12-21): `regional` → regional; `national` → national; `world` → worlds; `store championship` →
   store_championship; `store treasure cup` → store_treasure_cup; `treasure cup` → treasure_cup; `extra grand
   battle` → extra_battle; `flagship` → flagship; `heroines` → heroines_battle; `2on2` / `3on3` / `team battle` →
   team; `pirates party` → pirates_party; `sealed` → sealed; `release event` (also "Anniversary Event (… Release
   Event)") → release; `store tournament`, `instant event`, `beginners deck party`, `set sail`, `anniversary
   tournament` → locals; blank or anything else → other. Titles seen: "[December 2026] OP Store Tournament
   Event", "Instant Event", "[Europe] ONE PIECE CARD GAME ST-37 & ST-38 Release Event", "ONE PIECE CARD GAME
   Store Treasure Cup 2026 December", "[Europe] Heroines Battle Vol.2 [OP-14]", "[EN] ONE PIECE CARD GAME Store
   2on2 Battle", "ONE PIECE CARD GAME Extra Grand Battle for Stores 2026 June", "CS26-27 Store Championship
   October (Season 2) [EU]", "ONE PIECE CARD GAME Pirates Party 2026 Vol.1", "【December】Championship 26-27
   Regionals Season 2 [EU]", "[Europe] Beginners Deck Party Kit …", "[Europe] Set Sail Event [LD-01]". Every
   event's `team_count` was 1, the 2on2 ones included, so team events are told by title only.
6. **Sign-in and secrets** (platform): Windows: a `wry` window in a child process reading `localStorage.userToken`
   on `www.bandai-tcg-plus.com` (as the other app does); Android: a Kotlin WebView dialog doing the same, the token
   in the Android Keystore; Windows Credential Manager on desktop.
7. **Standings math** (model, pure): OMW (each opponent floored at 0.33, byes out), OOMW, order MP > OMW > OOMW;
   the manual's Swiss rounds / top-cut table (4–8: 3 / none … 1025–2048: 11 / top 32), overridden by TCG+'s own round
   count when linked; best / worst reachable rank from point brackets (exact bounds: who can still pass or be passed),
   a Monte Carlo of the remaining Swiss rounds for "likely"; top cut as single elimination.
8. **Screens**: Settings section, Events "From TCG+" list and import run, event screen provenance tags + refresh +
   standings table, simulator upgrade, notifications (Android notification, Windows toast); every locale.

### Tests
- Parsers against recorded (anonymised) responses; refusal and expiry paths; the token never logged.
- Rendered: sign-in state, the refresh filling rounds (against a local fake TCG+ server).

### Docs
- README feature line and Privacy section (what goes to Bandai), user guide section, development docs.

### Done when
- [x] Discovery done and reported to the user, and they chose to go on (2026-12-21).
- [ ] The live pairing's fields seen at a real event.
- [ ] Signed in, an event is filled from TCG+, on every target the API allows.

## 47. Register the app with Google's Android developer verification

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
