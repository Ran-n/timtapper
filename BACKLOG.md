<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 12:22:48.510256
+ Revised: 	2026/12/25 00:04:25.514615
-->

# Backlog

Ideas worth keeping that aren't planned yet. Planned work lives in
`TODO.md`; nothing here is picked up by "do next". Items are light on
purpose: the full spec is written when an item is promoted to `TODO.md`,
against the code as it is then.

| To do | Backlog |
|:-----:|:-------:|
| **3** | **1** |

Next backlog number: 3

## Index

- [B1. Make the release build faster](#b1-make-the-release-build-faster)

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
