<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 12:22:48.510256
+ Revised: 	2026/12/24 11:26:30.726196
-->

# Backlog

Ideas worth keeping that aren't planned yet. Planned work lives in
`TODO.md`; nothing here is picked up by "do next". Items are light on
purpose: the full spec is written when an item is promoted to `TODO.md`,
against the code as it is then.

| To do | Backlog |
|:-----:|:-------:|
| **2** | **2** |

Next backlog number: 3

## Index

- [B1. Make the release build faster](#b1-make-the-release-build-faster)
- [B2. Save the opponent's nickname and show stats per opponent](#b2-save-the-opponents-nickname-and-show-stats-per-opponent)

## Using the backlog

- Write for someone who has never seen the conversation: what happens today,
  what is wrong with it, and the result wanted.
- Number new items with "Next backlog number" (B1, B2, …), add them at the
  end, then increase that number. Deleting leaves a gap; nothing is renumbered.
- Keep the Index in file order: one `- [B<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled or deleted.
- Keep the count table above the Index equal to the items here and in `TODO.md`,
  in both files.
- Screenshots go in `docs/todo/B<n>-<slug>.png`, linked from the item.
- To build an item, promote it: it becomes a full `TODO.md` item and leaves
  this file.
- Items older than 6 months get reviewed: keep, promote or drop.

## Template

```markdown
## B<n>. <short imperative title>

**Added:** YYYY-MM-DD
**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Notes
- What is already known: files involved, constraints, related items, links.
```

---

## B1. Make the release build faster

**Added:** 2026-12-20
**Why:** releasing 2.4.0 took most of a day, and the user found that far too slow ("it's taking like a full day").
Most of it was scope added during the release (each addition meant a new round of fixes, tests and builds on three
platforms), full test rounds of 30–60 minutes per platform on a PC whose CPU and memory other projects kept at their
limit, and CI fixes that each cost a 15-minute Windows run. GitHub's release job (`.github/workflows/release.yml`) then
takes about 30 minutes, about 10 of them compiling `dioxus-cli` from source (`cargo install dioxus-cli`) on every tag.
**Goal:** a release whose code is ready goes out in about an hour.

### Notes
- Freeze what goes into a version when its release starts; anything new goes to the next one. Small releases (2.3.1
  took about an hour) are the fast case.
- Cache the installed `dx` and `b3sum` in the release job (keyed on `$DX`/`$B3SUM`, e.g. `actions/cache` on
  `~/.cargo/bin/dx.exe`), or download a prebuilt `dx` release binary with its checksum.
- Since the Google Play bundle has libraries of its own (2026-12-24), `packaging/android/build.py` compiles six instead of
  three: 46 minutes on a busy PC. The second build of each ABI recompiles what depends on `TIMTAPPER_RELEASE_TARGET`,
  the updater and up.
- Run the slow Android rendered suite only on what changed between passes, and in full once on the final code (the
  global "tests once at the end" rule); 2.4.0's final phone round was skipped by the user's choice.

## B2. Save the opponent's nickname and show stats per opponent

**Added:** 2026-12-21
**Why:** a round records the opponent's leader, its games and free-text notes (`Round` in
`crates/model/events/src/round.rs`), but not who the opponent was. Facing the same people week after week, there is
no way to see the record against one person, or to remember what they played last time.
**Goal:** each round can carry the opponent's nickname, picked from the names already used or typed new; Stats can
filter or group by opponent (wins, losses and games against them, and the leaders they played).

### Notes
- Asked for on 2026-12-21, not for 2.5.1.
- Per round, not per event: each round has its own opponent. A bye has none (`opponent: None`).
- A nickname is an identity: define "the same nickname" (case, surrounding spaces, look-alike characters) and have
  the database enforce it from the first line (a separate opponents table the rounds point to, BCNF).
- Touches storage and its migration (`crates/platform/storage`), backup import and export (`crates/model/backup`,
  older backups without the field still import), the round editor (`crates/ui/event`), stats (`crates/model/stats`,
  `crates/ui/stats`), share cards maybe (`crates/model/share`), and every locale.
- Settings must remember the Stats opponent filter like the other filters.
- Related: TODO 46 (Bandai TCG+) fills rounds from pairings and currently puts the opponent's name in the round
  notes; with this, it would fill the nickname field instead.
- Privacy: nicknames are other people's data, kept only on this device; keep them out of logs and screenshots.
