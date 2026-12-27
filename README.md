<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 15:48:36.910831
+ Revised: 	2026/12/27 14:03:56.898279
-->

<div align="center">

<img src="docs/logo.png" alt="The timtapper logo: a smiling card with a crown, beside the word timtapper" width="420">

# Timtapper

### Every round you play, remembered

A match tracker for One Piece Trading Card Game players. Log each round of an event as you play it, then see your win
rate, your best and worst matchups and how you do going first or second. Android, Windows and the browser, with no
account and no server.

<a href="https://github.com/Ran-n/timtapper/releases/latest"><img src="assets/badges/download.svg" alt="Download Timtapper" height="40"></a>

<a href="https://github.com/Ran-n/timtapper/releases"><img src="assets/badges/github-releases.svg" alt="GitHub releases"></a>
<a href="https://gitlab.com/Ran-n/timtapper/-/releases"><img src="assets/badges/gitlab-releases.svg" alt="GitLab releases"></a>
<a href="https://timtapper.breren.com/"><img src="assets/badges/open-in-browser.svg" alt="Open Timtapper in your browser"></a>

<a href="https://github.com/Ran-n/timtapper/releases/latest"><img src="https://img.shields.io/github/v/release/Ran-n/timtapper?label=version" alt="Latest version"></a>
<a href="#download-and-install"><img src="assets/badges/platforms.svg" alt="Runs on Android, Windows and the web"></a>
<a href="#questions"><img src="assets/badges/languages.svg" alt="In English, Español and Galego"></a>
<a href="LICENSE"><img src="assets/badges/license.svg" alt="PayBack License v2.1"></a>

<img src="assets/screenshots/event.svg" alt="An event in Timtapper: the leader played, the record, and each round with its opponent, die roll, turn order and result" width="300">

[Why](#why-timtapper) · [A closer look](#a-closer-look) · [Download](#download-and-install) ·
[Getting started](#getting-started) · [Privacy](#privacy-and-your-data) · [Questions](#questions) ·
[Run from source](#run-from-source)

</div>

> [!NOTE]
> Since 2.0.0 Timtapper is built in Rust: it starts faster on every platform, updates itself, and your events and
> settings carry over from 1.x. What changed is in [CHANGELOG.md](CHANGELOG.md).

---

## Why Timtapper?

After a locals you remember the last game, not the whole day. Timtapper keeps every round, so a season of events turns
into numbers you can act on: which matchups you lose, whether you should choose to go first, how a leader really does.

- **Logs a round in a few taps.** Tap the die roll, the turn order or the result to change it; there are no forms.
- **Knows the formats.** Swiss rounds, best-of-3 top cut and byes, for every official event type and your testing
  sessions; while you play, it tells you which tops you can still reach and how likely each is, and the
  **Simulator** tab says where every record finishes in a field of any size.
- **Shows what to fix.** Win rate, going first or second, the die roll and every matchup, filtered by leader, event
  type and set, and your win rate against each person you've played.
- **Keeps up with new sets.** Every leader up to the newest set ships with the app, and new sets arrive on their own.
- **Shares your results.** Event, matchup and summary pictures, ready for your group chat.
- **Reads your Bandai TCG+ events.** On Windows and Android, sign in to Bandai TCG+ and import your events, rounds and
  standings; it reads your events and tells you when a round is paired or an event ends. It enters or withdraws only when
  you tap Enter or Withdraw.
- **Your data stays yours.** No account, nothing sent anywhere; a backup file moves it to another device.

---

## A closer look

The app has four tabs: **Events** for every event you played, **Stats** for what they add up to, **Simulator** for
which top a record finishes in, and **Settings**.
An event opens on its own screen, where its rounds are edited in place.

<table>
  <tr>
    <td width="50%"><img src="assets/screenshots/events.svg" alt="The events list: each event with its leader, date, record and win rate" width="100%"><br><b>Events</b><br>Every event with its leader, record and win rate; search and filter them.</td>
    <td width="50%"><img src="assets/screenshots/round.svg" alt="A top-cut round played best of 3, with each game's turn order and result, and a bye shown with a jester" width="100%"><br><b>Rounds</b><br>Swiss rounds, a best-of-3 top cut with each game, and byes.</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screenshots/stats.svg" alt="The stats tab: win rate, recent form, going first or second, die roll and turn choice, under its filters" width="100%"><br><b>Stats</b><br>Win rate, first or second, die roll, every matchup and every opponent.</td>
    <td width="50%"><img src="assets/screenshots/picker.svg" alt="The leader picker narrowed to one colour and one set" width="100%"><br><b>Leader picker</b><br>Find a leader by name, code, colour or set; your usual opponents come first.</td>
  </tr>
  <tr>
    <td width="50%"><img src="assets/screenshots/settings.svg" alt="Settings: language, eight themes, light or dark mode, leader updates and backups" width="100%"><br><b>Settings</b><br>Three languages, eight themes in light and dark, backups.</td>
    <td width="50%"><img src="assets/screenshots/simulator.svg" alt="The simulator: 32 players, and the top, the percentage and the places each final record finishes in" width="100%"><br><b>Simulator</b><br>Type the field size: see the top and the top % each record finishes in, and the tops yours can still reach.</td>
  </tr>
</table>

Every screenshot follows your light or dark mode, as the app does. The app reads the same on a phone and on a
computer: on Windows its window opens phone-shaped and resizes freely.

---

## A locals in Timtapper

1. Before round one, tap **New event**. It's named "Local #4" and starts in the set that's out today; pick your leader.
2. After each round, add it and pick your opponent's leader: the ones you meet most are at the top.
3. Tap the die to say whether you won the roll, then the turn order and the result. That's the round logged.
   With the number of players typed in, the event shows which tops you can still reach, the record each needs
   and your chance of it, and updates them with every result.
4. You make the cut: switch the round to best of 3 and log each game. Who chooses the turn order is filled in for you.
5. Enter your final standing ("Top 4 · #3 of 32") and share the event's picture with your group.
6. At home, open **Stats** and filter by this leader to see which matchups to practise.

---

## Download and install

Get the newest version from the [latest release](https://github.com/Ran-n/timtapper/releases/latest), also on
[GitLab](https://gitlab.com/Ran-n/timtapper/-/releases).

| System   | File                                              | What it is                                                                                                         |
|----------|---------------------------------------------------|--------------------------------------------------------------------------------------------------------------------|
| Windows  | `timtapper-<version>-windows-x86_64-setup.exe`    | **The installer. Pick this one on Windows.** Installs for everyone on the PC, with administrator rights; choose **Install for me only** at its first question if you have none. Adds a Start-menu entry and an uninstaller. |
| Windows  | `timtapper-<version>-windows-x86_64-portable.exe` | The portable app: runs from any folder, installs nothing.                                                          |
| Android  | `timtapper-<version>-universal.apk`               | **Pick this one on Android.** Runs on every phone.                                                                 |
| Android  | `timtapper-<version>-arm64-v8a.apk`, `-armeabi-v7a.apk`, `-x86_64.apk` | Smaller, each for one kind of processor (most phones are arm64-v8a; armeabi-v7a is for old 32-bit phones). |
| Any      | [timtapper.breren.com](https://timtapper.breren.com/) | In the browser, iPhones included; nothing to install.                                                          |

The Windows and Android apps update themselves: they tell you when a new version is out and install it when you say
so. Your events and settings survive every update, and on Windows uninstalling keeps them too; on Android uninstalling
deletes them, so export a backup first.

> [!NOTE]
> Windows: Timtapper is not code-signed for Windows, so SmartScreen may say it "protected your PC"; choose
> **More info › Run anyway**.<br>
> Android: allow your browser or file manager to install apps when Android asks.

<details>
<summary><b>Check that a download is genuine</b></summary>

Every release file comes with a `.b3` checksum and a `.minisig` signature. With [b3sum](https://github.com/BLAKE3-team/BLAKE3)
and [minisign](https://jedisct1.github.io/minisign/):

```sh
b3sum --check timtapper-<version>-<file>.b3
minisign -Vm timtapper-<version>-<file> -P RWRCUK2o46xEXa+P4Nq04bTt6KE9jIKCiJs6Thawp4xGrLKbRtzfhwlD
```

"Signature and comment signature verified" and a trusted comment naming that version and file mean it is the file
the release was made with. If that key is ever lost or stolen, releases are signed with the backup key instead:
`RWSt6eIS21dQ3mk3buyf+X3/PawIBMel7ND2XnyOp5HhdMS/aqplvXjK`. The app checks every update the same way before it
installs it.

</details>

---

## Getting started

1. Install Timtapper from the table above, or open it in your browser.
2. Pick your language and theme in **Settings** if you like (it starts in your device's light or dark mode).
3. On **Events**, tap **New event**, choose its type and your leader.
4. Add a round for each opponent and tap the die, turn order and result.
5. Open **Stats** once you have a few events.

Every screen in detail: the [user guide](docs/user-guide.md).

---

## Privacy and your data

- **No account, no tracking.** Timtapper has no analytics, no ads and no crash reports; the developer receives nothing.
- **Your events stay on your device.** In the browser they stay in that browser; clearing the site's data deletes
  them.
- **Bandai TCG+ (optional).** Signing in to Bandai TCG+ keeps your session on your device only. Timtapper then reads
  your events from TCG+ and nothing else; the other players' names and member numbers from the standings and rounds
  are kept on your device and in the backups you make. See [PRIVACY.md](PRIVACY.md).
- **What goes over the network:** the list of One Piece TCG sets and new leaders from optcgapi.com (and the newest ones
  from Timtapper's own list on GitHub), set release dates from Limitless TCG, and,
  each time it opens and every hour while it stays open, whether a new version is out (GitHub and GitLab; turn it off
  in **Settings › Updates**). None of it carries anything about you or your matches.
- **Backups and share pictures** are files the app makes for you; they leave your device only if you send them.

The full policy: [PRIVACY.md](PRIVACY.md).

> [!WARNING]
> Uninstalling the Android app or clearing the browser's site data deletes your events for good. Export a backup now
> and then (**Settings › Export backup**).

---

## Questions

<details><summary><b>Is it free?</b></summary>

Yes, for personal and non-commercial use. Using it commercially means sharing revenue with its contributors, as the
[PayBack License v2.1](LICENSE) explains.
</details>

<details><summary><b>Do I need an account?</b></summary>

No. There is no account and no server; everything stays on your device.
</details>

<details><summary><b>Which devices does it run on?</b></summary>

Android phones and tablets, Windows 10 and 11 (64-bit), and any modern browser, iPhones and Macs included.
</details>

<details><summary><b>Which languages is it in?</b></summary>

English, Español and Galego. It starts in your device's language when it's one of them, else in English; change it
in **Settings**.
</details>

<details><summary><b>Can I move my events to a new phone or computer?</b></summary>

Yes: **Export backup** in **Settings** writes a file; **Import backup** on the other device restores it. Every older backup still
restores.
</details>

<details><summary><b>How do I update it?</b></summary>

The app tells you when a new version is out: tap **Update and restart**. **Settings › Updates › Check now** asks at
once. The browser version updates when you reload the page.
</details>

<details><summary><b>A new set is out but its leaders are missing</b></summary>

The app checks for new sets once a day when it starts; **Settings › Update leaders** checks now. More in the user
guide's [Troubleshooting](docs/user-guide.md#troubleshooting).
</details>

<details><summary><b>Android warns the app may be harmful or asks to scan it</b></summary>

That is Google Play Protect, which warns about every app installed from outside the Play Store that it hasn't seen
before; Timtapper is new and each version is a new file, so it is "unknown" to it. The app asks for no sensitive
permission (only the internet, installing its own updates, and notifications, which it asks for when it first follows a
TCG+ event). A new version can even show
**Harmful app blocked** until Google has looked at it (it did for 2.2.0 and 2.5.1). Tap **Scan app** or **Install
anyway** (under **More details**). If there is only **Got it**, you can turn off **Scan apps with Play Protect** (Play
Store › your picture › Play Protect › the gear), install, and turn it on again straight after. Before that, you can check the file against the BLAKE3 checksum and
signature published beside it on the release page. An update from the app itself is checked against that signature before Android's installer
gets it.
</details>

<details><summary><b>Is it made by Bandai?</b></summary>

No. Timtapper is a fan-made tool, not affiliated with or endorsed by Bandai, Eiichiro Oda or Shueisha. Leader
portraits are small crops of the official card art, which belongs to its owners.
</details>

<details><summary><b>How do I report a problem?</b></summary>

Open an issue on [GitHub](https://github.com/Ran-n/timtapper/issues) or
[GitLab](https://gitlab.com/Ran-n/timtapper/-/issues); [CONTRIBUTING.md](CONTRIBUTING.md#reporting-bugs) says
what to include. **Settings › About** has a link too.
</details>

---

## Run from source

You need [Rust](https://rustup.rs/) (`rust-toolchain.toml` picks the version) and the Dioxus CLI
(`cargo install dioxus-cli --version 0.7.10 --locked`).

```sh
git clone https://github.com/Ran-n/timtapper.git
cd timtapper/crates/app/timtapper
dx serve --platform desktop
```

**Test it:** `cargo test --workspace --features timtapper/desktop`

**Build it:** `dx build --release --platform desktop` (or `web`, or `android`)

Android, the web, the rendered tests and releases: the [development guide](docs/development.md).

---

## Contributing

Contributions are welcome: [CONTRIBUTING.md](CONTRIBUTING.md) explains how. Contributors are recorded in
[CONTRIBUTORS](CONTRIBUTORS), which is also the licence's revenue-share record.

---

## Technical details

| Document                                   | What's in it                                                         |
|--------------------------------------------|----------------------------------------------------------------------|
| [User guide](docs/user-guide.md)           | Every screen in detail, troubleshooting and where to get help       |
| [Development guide](docs/development.md)   | Building, testing and releasing on every platform                   |
| [Design decisions](docs/design-decisions.md) | Why the app is built the way it is                                 |
| [TODO.md](TODO.md)                         | Planned work, in order                                               |
| [CONTRIBUTING.md](CONTRIBUTING.md)         | How to report bugs, suggest features and send changes                |
| [CHANGELOG.md](CHANGELOG.md)               | What changed in each version                                         |
| [CONTRIBUTORS](CONTRIBUTORS)               | Who contributed, and the revenue-share record                        |
| [PRIVACY.md](PRIVACY.md)                   | The privacy policy                                                   |

**Built with** Rust, [Dioxus](https://dioxuslabs.com/), SQLite and tiny-skia.

**Credits:** [Poppins](https://fonts.google.com/specimen/Poppins) (SIL Open Font License),
[Material Icons](https://fonts.google.com/icons) (Apache License 2.0), the bye jester from Microsoft's
[Fluent Emoji](https://github.com/microsoft/fluentui-emoji) (MIT), card data from [optcgapi.com](https://optcgapi.com)
and [Limitless TCG](https://onepiece.limitlesstcg.com/), badges by [shields.io](https://shields.io) with logos from
[Simple Icons](https://simpleicons.org) (CC0). Every licence is readable in the app: **Settings › About › Read the licence**.

---

## License

[PayBack License v2.1](LICENSE): free for personal and non-commercial use; commercial use shares revenue with the
contributors.

---

<div align="center">

<a href="https://breren.com"><img src="assets/breren-logo.svg" alt="The Breren logo" width="56"></a>

Made by **[Breren](https://breren.com)**

</div>
