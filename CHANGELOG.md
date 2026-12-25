<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/11 15:48:36.981408
+ Revised: 	2026/12/25 18:05:40.135872
-->

# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.9.0] - 2026-12-25

### Added

- Events: **Tops you can reach**. While you play, the event shows for each top whether it is guaranteed, out of reach or your estimated chance, and the record it needs. The estimate uses your win rate, your record against the round's opponent and, on a TCG+ event, the real standings.
- Events: a round against someone you have played before shows your record and win rate against them.
- Stats: Matchups and Opponents can be searched, sorted (most played, best or worst win rate; most recent for people) and limited to a minimum number of matches.

### Changed

- Stats is redesigned: Overview, Matchups and Opponents are separate views, so your win rate against each person is one tap away instead of at the bottom of the page. The filters are one row that shows what is on, how many events count, and a button to clear them; the Events tab uses the same row.
- The Simulator is redesigned: type the number of players and it lists every final record with its top, its top percentage and its places. Below, a record so far shows the tops it can still reach.

### Removed

- Events: "On track for Top N" and **Simulate this event**, replaced by Tops you can reach.
- The Simulator's Target and Top cut fields: every top is now shown at once.

### Fixed

- The Simulator and the event page named the top from the middle of a record's possible places, so 4-1 of 32 players read "Top 4" though it can finish #6. They now name only the top it is sure of.

## [2.8.0] - 2026-12-25

### Changed

- The license is now PBL v2.1; earlier releases stay under v2.0.
- Registered the Android app with Google's Android developer verification: the APKs are tied to a verified developer, as certified phones require for apps from outside Google Play (in some countries now, everywhere from 2027).
- The Windows installer installs for all users by default, into Program Files, and asks for administrator rights. Its first question still offers to install for you alone. An update keeps the copy you have where it is.
- The Google Play bundle (`.aab`) has no in-app updater and doesn't ask to install apps: Google Play updates that copy, and Settings › Updates says so. The APKs update themselves as before.
- CI: the checks run on the PC before each push; GitHub runs them only for pull requests and by hand, and the Android build at a version tag too. Nothing changes for you.

### Removed

- The GitLab copy of the web version (ran-n.gitlab.io/timtapper) no longer updates. If you use it, export a backup there and import it at timtapper.breren.com.
- Codeberg: the project no longer publishes there, so the links to it are gone. What is there stays online without updates (the web app at 2.6.0). If you use the web app at ran-n.codeberg.page, export a backup there and import it at timtapper.breren.com.

### Security

- Updating a copy installed for all users: the step with administrator rights writes only in the program's folder, checks the download in memory before writing any of it, and no longer runs the new version to ask its number. Another program of yours could have led one of its writes to a folder of its choosing before, once you had said yes to Windows.

### Fixed

- Android: opening the app on a phone in dark mode no longer flashes a light screen, or a grey and a black bar, before the first page.
- Refreshing a TCG+ event after deleting one of its rounds puts your notes, leaders and dice back on the right opponents: they moved one round down before. The standings saved for each round now move with it too.
- Merging an imported TCG+ event you had deleted a round from puts its later rounds on the ones with the same opponents, when you had typed their names or picked their leaders.
- Merging an imported TCG+ event into one you added by hand keeps what you had changed on the imported one (the placement, a round's notes, a corrected result), and the opponent names you had typed.
- Pressing **Enter this event** or **Withdraw** twice in a row sends it to TCG+ once.
- When TCG+'s answer to an entry or a withdrawal doesn't arrive, the list is read again with your entries and the app says to check it before you try again. A withdrawal TCG+ turns down says that you're still entered. When the upcoming events can't be read again, the list stays with the reason over it, and there is **Try again**.
- After TCG+ blocks the calls (its rate limit), trying again works on every screen once two minutes have passed: until now only resuming an import, signing in again or restarting the app let calls through.
- An entry no longer fails because the TCG+ sign-in expired while you answered the event's questions: it is renewed first.
- With more than 50 entered events, one you withdrew from no longer stays marked as entered.
- Signing out of TCG+ during **Import all** no longer leaves its progress bar stuck, and a sign-in being renewed at that moment is forgotten too.
- When your TCG+ sign-in expires during an event, the app stops asking TCG+ until you sign in again: it asked every five seconds.
- After you enter or withdraw, the upcoming events show it at once: they went by the entries last read.
- A TCG+ event you have entered shows as imported, and opens as the right event, also when TCG+ gives your entry a number of its own.
- An event from a TCG+ organiser with a name over 120 characters can be imported.
- A store you type with more than 120 characters is refused with the reason, instead of a database error.
- If the data was saved by a newer version and the update check fails, the start screen says why and has **Try again**, instead of only asking you to update.
- Big fields no longer freeze the app: the exact best and worst finish (the Simulator, and an event's "On track for" line) took seconds from a few hundred players on, and takes about a tenth of a second at most for any field in the rules' table. For far bigger ones the Simulator says when a record can't be worked out, also for one that can't happen, where it asked for the number of players again.
- Long names (leaders, opponents, the choice in a list) wrap instead of being cut with "…".
- In the lists you choose from, Escape closes only the list and not the leader picker around it, Tab moves on, the arrows open a closed list, and shortcuts such as Ctrl+A no longer change the choice.
- The "Finished", "In progress" and "Possible duplicate" tags have their background colour.
- Tapping a round over a TCG+ event's **Standings** shows that round's table at once.
- A screen reader says what a round's die, turn and result badges show, not only that they can be changed, and moves through a TCG+ event's standings by column.
- Counts of one read "1 player not shown", "1 of 1 event" and "1 picture could not be downloaded".
- Galician: "rolda", "chave", "lapela" and "copia de seguranza" are used everywhere.
- A leader update without a leader's name keeps the name the app has.
- A TCG+ event that has only its own title (such as a big organiser's Treasure Cup) is imported and listed with its type and name, not as Other under the organiser's name. Refresh an event imported before to correct it.
- On Android, the app opened again within about a second of swiping it away no longer stays on its start screen.
- On Android, the status and navigation bars have the app's colour, and follow the phone when it switches to dark mode with the app open: they stayed light, with white icons that couldn't be read (grey and black before Android 15).
- On Windows, opening the app in dark mode no longer flashes white for a moment.
- On the web, a first visit shows the start screen's colour, light or dark, instead of a white page while the app downloads.
- CI: GitHub's Android build links with the NDK's own compiler (the project's linker wrappers run on Windows only) and finds Gradle and the signing tools on Linux, and its check for the builder's name passes over GitHub's own account. Nothing changes for you.
- CI: the Android check looks at the screen only once the app says it is ready and its start screen is gone, so an app that stays blank fails it. Nothing changes for you.
- Tests: the Windows tests that open a file dialog skip where another program replaces Windows' own, whose window stayed on the screen, and the web upgrade test opens the old app's language menu until it is there. Nothing changes for you.

## [2.7.0] — 2026-12-23

### Added

- From TCG+ shows upcoming events around your stores (the next four weeks, within a chosen radius).
- Enter and withdraw TCG+ events from Timtapper, with TCG+'s questions answered in the app: an Upcoming row has Enter (its questions, then Enter this event, with TCG+'s answer in words) and an entered row has Withdraw (with a confirm).
- On an event day, your TCG+ events are imported and followed by themselves, with notices for each pairing and your finish, from any screen (Timtapper open; on Android, while the app runs).
- Merge an imported event into the one you added by hand from its ⋮ menu; events that may be the same are tagged "Possible duplicate" (Not the same keeps them apart), and Import all sets aside the ones you may already have under "Check these".
- Import all says how many events it set aside to check ("· N to check" on its progress line), and a merge from an event's menu can be undone right there: **Undo merge** shows at the top of the hand-made event's screen until you leave it.
- Importing a TCG+ event you already added by hand asks whether to merge them: **Merge** makes one event with everything from both (what you filled in stays yours, and TCG+'s result wins where they differ), **Keep both** imports it as a new event, and **Undo merge** puts the hand-made event back as it was.
- Events can be finished: **Finish event** closes an event to new rounds (no Add round or Add bye) and shows a
  "Finished" tag on the event and its list card; **Reopen** undoes it. Past events finish by themselves when the app
  opens, unless you reopened them by hand.
- Backups: version 5 carries each event's finished state; versions 1 to 4 still restore (finished is read from the date).
- From TCG+ opens at once with your last list and loads older events as you scroll
- Stats show your record against each opponent: one row per person with the matches, record, win rate and last played, under the Stats filters; a tap opens every round you played them, with their leader, and a tap on a round opens its event. A person is one row across name spellings (their TCG+ member number when there is one)
- Rounds you add by hand can carry the opponent's name: an "Opponent's name" field in the open round, with suggestions from the names you have played (most played first, capitals don't matter). It shows as the round's title and counts in Stats › Opponents; a name TCG+ gave can be changed, and a refresh keeps your change.
- Settings › Bandai TCG+ has "Remember my e-mail on this device" (off by default): the next sign-in fills in the e-mail; the password is never kept
- Leaders of Bandai's newest sets reach the app within a day: a daily job reads the new sets and opens a pull request, with each new portrait shown, so a person checks the faces before they go out

### Changed

- Imported rounds lead with the opponent's name; the table is a small detail under it, and the separate line at the bottom of the round is gone.
- Sets show their stage after each structure deck (OP18.1), and the set filters can pick a stage (OP18 keeps every stage)
- The README's screenshots show this version's screens.
- The web build's tests and the logo drawing use Playwright's own Chromium instead of the installed Edge, whose start crashed Windows 10 (blue screen 0x1A). Nothing changes for you.
- The web build's start-up test reads the time from the page's own clock; it could add up to half a second of its own. Nothing changes for you.
- The test of moving from the old Python site blocks every host but that site's CDNs again (they go through Tor), and opens the page anew as a returning visitor does. Nothing changes for you.
- The Android screen tests launch the app again when Android drops the run's first launch, and give a swiped-away app the second Android needs before opening it again. Nothing changes for you.
- The live follower's timing (the entered read every 15 minutes, each running event every 3) is decided in one place and tested with a fake clock. Nothing changes for you.
- The TCG+ sign-in opens straight on the login, says what to do in one line, and says in words when Google or Apple sign-in is refused inside the app
- Settings shows your Bandai TCG+ account as a compact card (initial, name, member number, two switches, a quiet sign-out that asks first); the From TCG+ button is a small button with your initial in the Events top bar, and From TCG+ shows your name
- Each value from TCG+ keeps its own TCG+ tag: each game's result, the table line, and the event's own fields. Changing a
  value by hand removes only its tag. The round-level tag is gone. On a 2.6.0 import a changed result may be replaced by
  TCG+'s on the next refresh, since TCG+'s result is the official one.
- Imported TCG+ events close themselves when TCG+ publishes the final results; a running one stays open past midnight.
- Events have a Store field under the name, with suggestions from the stores you have used. TCG+ imports fill it from the organiser instead of the notes, and earlier imports are moved over (their notes are kept if you edited them).
- The database moves to schema revision 0008 when this version first opens it (an event's finished state; past events
  arrive finished).
- CI: GitHub builds the Android app (unsigned, release configuration) and starts it on an emulator, which fails when the first screen isn't drawn
- The leader filter on Stats and Events opens the leader picker, with the leaders you have played and "All leaders"
- Every dropdown list follows the app's theme and colours, not the system's
- The New event button is a round + that no longer covers the last event
- Event cards show the leader's card code beside the name
- CI: the Rust checks move into `packaging/ci.sh` (`bash packaging/ci.sh rust`), the same script GitHub's `check` and GitLab's job run for the Python checks (`… python`). `bash packaging/ci.sh` runs them on the PC before a push

### Fixed

- A tap at the edges of the screen beside an open dropdown (Event type, Set) now closes its list; before, a strip at each side did not count as outside.
- The opponent's name typed in a round stays as typed (it was cleared by each keystroke), and the next round suggests it, without accents.
- A Windows system notification is no longer refused as "Element not found" when the app's id has not been registered by a toast yet (the first one after the Start-menu shortcut is written); the toast registers the id and shows.
- An update whose files don't verify on one forge is skipped for the next release that does (the other forge's, or an older one), instead of failing the update
- The leader picker's search starts empty after you pick a leader, so filling round after round needs no clearing
- Imported events get short names without the game, the type or the date, which the card already shows (the From TCG+ list too)
- Imported TCG+ events get their set from their date, including the ones imported before this version
- Standings show the players' names (imported events get them at their next refresh); a hidden row says "Hidden player"
- Importing one TCG+ event no longer waits for the list or for Import all to finish: the row shows Importing…, then Imported with Open, and the list stays on screen (a reload keeps its rows under Updating…)
- Entering dice on a game of an imported round no longer hides TCG+'s results, so later games still arrive from TCG+.
- Android's Back closes an open overlay (the leader picker, the event's ⋮ menu, a confirm dialog) before it leaves the screen: one press has one answer, the event page's, instead of two handlers writing the same page hook at start.
- The events list keeps its spacing again: the cards, the search field and the open filters no longer touch.
- The type, store, date and other fields of an imported event show their whole value on a narrow phone: the TCG+ tag sits on the field's border instead of taking the value's room (the type wasn't shown at all).
- An imported round shows the opponent's name in full where it fits: its TCG+ tag moved under it, and on a phone the badges go below the name.
- The questions of an Upcoming event use the whole width of its card, Enter and Withdraw look like the app's other buttons, and the number of places is translated.
- An event called by its store's name shows the store once, not twice.
- The question "You already added this event by hand. Merge them?" shows across its whole card in From TCG+ (its row came out one letter per line), and its candidates show day, leader and rounds apart.
- Entering or withdrawing that TCG+ refuses, or an Upcoming list it doesn't answer, says to try again; it said "This event couldn't be imported".
- Opening an event checks its running TCG+ event at once (the live follower wakes), so its notification permission is asked on Android without waiting up to three minutes. Opening it again checks it again, at least five seconds after the last check (it waited for the rest of the three minutes).
- Building the Android test APK (`build_driven.py android`) no longer fails at the link step: `packaging/android/signing.py` quotes its own return type, which Python 3.13 evaluates at once
- Android's rendered tests (the test driver, not the app): the phone driver waits out a dark-mode change before it reads the system bars, the permission test waits for the app's ask, the back-key test waits for the page's back handler, and the web repeat-visit test's server listens with a wider backlog. The activity logs each back press's answer under `timtapper.back`

## [2.6.0] — 2026-12-22

### Added

- Bandai TCG+ link (Windows and Android; the web version has none of it). Settings › Bandai TCG+ signs in with your Bandai Namco ID in a TCG+ window, shows your player name and member number (kept for offline use) and signs out; the sign-in stays on the device, in Windows Credential Manager or the Android Keystore, never in a backup or a log, and the window's own storage is deleted after each sign-in. Timtapper only reads from TCG+: one call at a time, two seconds apart, stopping at the first refusal
- Events › **From TCG+**: your entered and past TCG+ events, newest first, each marked imported or not. Import one, or **Import all** in the background with its progress (12 of 354 · importing …), Cancel and Resume, and the reason in words when TCG+ stops it (blocked, sign-in expired, offline). An imported event gets its name, type (from the series title), date, store, player count, your placement, every round (table, result, the opponent's name and member number), the final standings table with every player's record, points, OMW and OOMW, and your leader where the event had deck registration. Opponents' leaders, the die and the turn order stay yours to fill: a round without its leader offers **Leader to fill**
- Imported data shows a **TCG+** tag (the events list marks imported events too); a field you change loses its tag and a refresh never overwrites it, and rounds you add by hand stay. The event screen says when it was last updated from TCG+ and has a **Standings** section: the latest round's table with your row highlighted, the top rows and the rows around yours (**Show all** for the rest), and a round picker when more than one round's table is kept
- Live events: an imported event that starts today refreshes every three minutes while it is open (and on **Refresh**), keeps each round's standings, and tells you when a round is paired and when the event has ended: in the app, and as a system notification (a Windows toast, an Android notification on the "Live events" channel) when you're in another app. Android asks for the notification permission when you first follow a running event; Settings turns live notices off
- Simulator: the exact best and worst finish still possible for your record (every result the Swiss pairing rules allow), the likely finish from 300 simulations, a target (the top cut or a prize line such as top 64) with whether it is still possible, guaranteed or out of reach and the record it needs, and the top cut's path to the title. Rounds and top cut follow Bandai's table for the field size and can be changed. **Simulate this event** opens it from an event with its field, rounds, cut and your record. The finish of a record and the table of every record show once the record is final (all its rounds played)
- Backups: version 4 carries the TCG+ data (sources, your marks, the standings tables); versions 1 to 3 still restore

### Changed

- The database moves to schema revision 0007 when 2.6.0 first opens it, keeping every row: it records where each event and round came from, lets a round wait for its leader, keeps the standings, and refuses what the app never writes (a date's shape, names over 120 characters, more than 64 rounds…). The Python app (1.x) can no longer open it
- The event screen's "On track for" line and the simulator's table of records use the exact best and worst finish instead of an estimate; on an imported event the line uses its latest standings
- A round whose leader isn't picked yet counts in your records but makes no matchup ("Unknown leader" is gone from the stats)
- Tests: test builds never reach TCG+ (they call a local fake on 127.0.0.1 only and keep a fake sign-in in their data folder); rendered tests cover every TCG+ screen, the live notices and the notification permission on Windows, web and Android; the Android driver waits for the WebView's page before Playwright connects, sizes the WebView to the exact pixels its baselines use, waits for the logo's cheer to end on its own instead of a fixed 500 ms, and the emulator renders in software (`-gpu swiftshader_indirect`) to steady the New event button's "+" anti-aliasing across boots; the new crates join the mutation run's list; the Windows notification test skips on GitHub's runners, which have no notification platform

### Fixed

- The all-users update test passes: the elevated helper of a test build trusts the key compiled into it (a release build still trusts only the release keys, and no build takes one from the environment)
- The Android screen tests size the emulator's display so the WebView is the same size on every boot, 1082 × 2211 px (the status bar's frame lags its cutout after a resize, so the size settled too early), and the dark-theme test's setting reaches Android (it was stored with literal quotes)
- On a touch screen a tapped event card, leader option or icon button no longer stays highlighted until the next tap: its hover style applies only where a pointer can hover

## [2.5.1] — 2026-12-21

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- On Android, *Update and restart* failed with "the file couldn't be saved" since 2.4.0. 2.4.0 and 2.5.0 can't fetch this fix themselves: install it once from the release page, and the updates after it work again

## [2.5.0] — 2026-12-21

### Added

- Tap the logo, wherever it is, and the champion cheers: he squats, jumps with his arms waving and his legs kicking, and his crown wobbles as he lands. Tap again to replay
- Double-tap the logo in Settings › About to see him full screen; tap beside him, the close button, Escape or Back to close it

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- A build from source without the desktop window no longer warns about the window's unused start colour

## [2.4.0] — 2026-12-20

### Added

- The leaders of starter decks ST37 (Monkey.D.Luffy) and ST38 (Mr.0(Crocodile)), out on 18 December; those of OP18 and EB05 now ship with the app instead of only arriving online
- New leaders can arrive without updating the app even before optcgapi.com has them: the daily check and **Update leaders** also read Timtapper's own list on GitHub
- **Other leader**, always at the end of the leader list whatever you search: a stand-in with its own picture for a leader the app doesn't have yet, yours or an opponent's. Pick it, and change it to the real one once that is listed. It is never your best or worst matchup
- Event type **Store Treasure Cup**, for a Treasure Cup your store runs, apart from the regional-level Treasure Cup. Versions before 2.4.0 can't read your events, or a backup of them, once one has this type

### Changed

- New logo: a smiling card with a crown, on a blue background as the app's icon everywhere, and on its own inside the app and on share images
- Settings no longer ends with a Thanks section: the third-party licences are inside **Read the licence** in Settings › About, out of sight until you open it; About starts with the app, its version and its author, and ends with the fan-made notice in small print
- The log no longer holds your account name: folders in it start from `~`, your home folder
- The Spanish and Galician win and loss letters read V and D
- The licences name the Material Icons' licence as Apache License 2.0 (it was wrongly given as Creative Commons Attribution 4.0), and its bundled text is Apache 2.0 with Google's copyright line
- The Simulator refuses a player count above 100,000 with the event's own sentence, and a count with a sign such as `+4`, as the event does
- The log's share lines hold a file's type and size, never its name
- Android: the universal APK installs over the smaller APK of the same version too (Android refused it, and uninstalling to get past that deletes the events)

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Windows installer: installing into a folder of your own (Downloads, say) deleted every other file in it, on any install with the 2.2.0 installer and on updates with the 2.3.0 and 2.3.1 ones (2.3.0's note below says it was fixed; that covered first installs only). The installer now removes only the old Python app's own files, and only where that app is installed. This can't bring back files already deleted: if you installed Timtapper into a folder of your own, check it against your backups or the Recycle Bin
- On the web, two open tabs overwrote each other's data. Now only one tab opens it, and the other says "Timtapper is open in another tab"; in a browser that can't tell its tabs apart, the tab left behind stops saving and keeps a banner with a Reload button
- On the web, two changes made in quick succession are both saved: the second failed with "Could not save to this browser's storage" and left the later change unsaved
- Leader names and sets fetched online are no longer undone at every start by the list the app ships with, and after an upgrade the online list is fetched again at once, so what was undone comes back
- On the web, a leader update the browser refused to save is no longer reported as updated and remembered as done: it is told, and checked again at the next start. Release days the daily check finds are kept too
- A leader update that left a portrait out is retried at the next daily checks, whether you started it or it ran by itself
- Windows "Save as" writes through a temporary file: a save that fails (a full disk, say) leaves the file you chose to replace as it was
- On the web, a share whose download has started is no longer reported as failed when a step after it fails
- Searching and the names of shared files read accents as plain letters in more languages: "Sábado" is "sabado" in a file name (it was "s-bado"), "Şanlıurfa" is "sanliurfa", Dvořák is "dvorak", and "İzmir" is found by "izmir". A name with no Latin letters is `timtapper-event.png`
- The first tap on a turn-order badge that the rules fill in (after a lost game 1, say) changes what it shows; before, it showed the same choice again
- Android: the app no longer closes when the phone's theme changes while it is open (new wallpaper colours, another navigation style, or the first moments after the phone starts)
- A leader whose name holds a bracket, such as Mr.0(Crocodile), keeps it when the leaders are updated online
- Android: on a narrow phone the filter button beside the events' search is no longer cut off at the edge of the screen
- A switch that is off can be told from its background in every theme, light and dark
- The Filters button stays in place, dimmed and focusable, while a filter is picked
- A leftover update report from an earlier failed update no longer blocks the report of the next one
- An event's date typed with the keyboard is saved when you leave the field or press Enter, not at each change, so a year typed digit by digit is no longer refused halfway or reset under the cursor
- Android: picking a backup near the 50 MB limit no longer freezes the screen while it is read, and a read the phone runs out of memory for is reported instead of closing the app
- A backup refused for a value that looks like a placeholder, such as `{event}`, shows that value as written in the message
- The Simulator's player count refuses "1e" or "-" with a message and keeps the size, instead of clearing it
- Two sentences told in one notice are separated by a full stop
- A new event you left untouched that can't be deleted is told, and stays in your events
- Busy buttons ("Update leaders", "Check now") keep focus while they're busy, and the Simulator's steppers at their limit show the normal cursor
- A first start stopped while the database was being created no longer leaves the app refusing to open on every later start
- Events:
  - a new event whose set couldn't be saved is not left half made, and a deleted or new event is always saved before the screen moves on
  - a placement or player count that isn't a whole number, or breaks a rule, is refused with a message and the saved number comes back; clearing the date, or typing a year outside 2000 to 2100, says so and keeps the old one; a refused entry keeps the keyboard where it was
  - changing the date of an event whose set was "Not noted" no longer fills in a set
  - an event stops at 64 rounds (Add round is greyed out there), so every backup the app writes can be restored
  - lowering a round's best-of never drops games that hold a result unless you confirmed it; a refused round note no longer looks saved
- Screens and keyboard:
  - every screen works with the keyboard: event tiles, round heads and your leader are buttons, dialogs keep focus inside and close with Escape, the focused control is outlined, and round type, best-of and the Look's mode move with the arrow keys
  - screen readers name each group of choices
  - Android's back closes an open menu, question or leader picker before it leaves the screen; the event menu also closes when you tap outside it
  - on the web, the back arrow on an event opened from a link goes to the events list instead of leaving the site
  - the leader picker shows the set it is filtering by, and forgets a set that is no longer in the catalogue
  - pills, dice and the Settings switch keep their colours on older Android phones (Android 11's WebView)
  - a licence text that failed to load has a Try again button
  - the Windows window always appears, even if the page is slow to draw
- Messages: every error is one full sentence in your language, with the technical detail only in the log; a failed read says it couldn't read the data and a database that couldn't be opened says that, neither says a change wasn't saved; a setting that couldn't be remembered says so; the simulator refuses a field size that isn't a whole number from 1 up
- Backups: picking the same file again after cancelling imports it, and on Android a picker that won't open says so; a file over 50 MB, a code that is too long or an event with more than 1000 rounds is refused with a message naming where; a database from a Python version before 1.5 says to open it there first
- Settings: a settings file that can't be read is kept beside the new one (`settings.unreadable.json`) instead of being lost; settings and remembered choices are written to disk before they replace the old file, so a power cut can't empty them; settings carried over from the Python app are tried again at the next start if any of them couldn't be read or saved
- Updates:
  - leaving Settings no longer stops a leader update, an update's download or the daily check
  - turning the daily check off stops it at once, and a check no longer starts a second daily check beside the first
  - a prerelease on one site no longer hides a newer stable version on the other
  - a per-user update checks the very copy it installs, so a file changed after its check is refused
  - an update's new program is fully written to disk before the old one is moved aside
  - an update cut off by closing the app leaves at most a partial file, which the next start removes
  - a restart into an update stops the app's work first (up to 1.5 seconds, as closing does); if the restart doesn't happen, the app keeps running with its checks
  - an all-users update gives up waiting after 10 minutes and keeps its download (it may still finish; restart later to see), and removes the old program it moved aside, at the next restart if it is in use
  - an all-users update that fails now says why in the app's log
- Behind the scenes: start-up clean-up runs in the background, so the window doesn't wait for it; the update checks sleep until they are due instead of waking several times a second; a crash in any part of the app is written to the log
- An update that installed but couldn't start again says so, with its version and the reason, and asks you to close Timtapper and start it yourself; the banner and Settings › Updates no longer say it starts when you close Timtapper, because it never did
- Cancelling an update's download goes back to the offer without an error, also as it finishes (the update was installed anyway); while the update is put in place the app says "Installing" and offers no Cancel
- Two copies of Timtapper open at once (installed and portable) no longer undo each other's settings: each save changes only the setting it made
- At start, Timtapper says when it moved an unreadable settings file aside (naming the file) and uses the defaults; a settings file that is only locked for a moment is not moved aside
- Going back to the events list always returns to the place you left; it could land somewhere else on Windows and Android
- In a small window: the themes keep two columns, an event's type is no longer cut off beside the date, and the update banner's × stays beside its text
- "Best matchup" and "Worst matchup" leave out rounds whose opponent wasn't noted, so "Unknown leader" is never one of them (those rounds stay in the list)
- When the database can't be opened, the start screen says what to do next: close any other copy of Timtapper, or on the web reload the page

### Security

- An all-users (administrator) update checks the release signature again in its administrator helper, and only ever replaces its own program; until you update to this version, an all-users install could be made to install another program if you said yes to a Windows administrator prompt you didn't expect, so say no to any you didn't ask for
- The signing tool's secret key is readable only by its owner on Windows too; its `verify` trusts only the built-in keys unless told otherwise
- Card data downloads have size limits and timeouts on every platform, and the app fetches them over HTTPS only (a redirect to plain HTTP is refused); the leader tool's downloads through its proxy are HTTPS only too
- The all-users update's administrator helper writes its report only as a new file beside a download the app made, never through a link anywhere on that folder's path, and reads and copies no more than the update size limit, so an administrator prompt can't be used to write or overwrite files elsewhere
- The release build's GitHub actions are pinned to exact versions

## [2.3.1] — 2026-12-15

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Android: 2.3.0 opened on a blank dark screen every time; if you're on 2.3.0, install this version's APK from the download page over it (your events are kept), since 2.3.0 can't show its own update

## [2.3.0] — 2026-12-14

### Added

- The leader picker keeps its search, colours and set as you left them, and your last 30 events each keep the rounds you left open, also after a restart
- When Android's installer was cancelled, the update banner and Settings › Updates offer **Try again**

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Windows installer: a first install into a folder you chose that already held other files (Downloads, say) deleted them; it now adds only the program, and only an earlier Timtapper install's own files are cleared
- Android: an update's confirmation asked for while you were in another app now opens when you come back to Timtapper, instead of never
- Every reason an update can fail is now in your language; a technical one says the details are in the log instead of showing raw text
- An update failing with administrator rights now says why in the log; one that hangs while checking the new program's version gives up after 30 seconds
- An update cancelled or failed midway leaves no half-copied program beside Timtapper; an all-users install's leftover old program is removed when Timtapper is uninstalled
- When GitHub and GitLab both have the newest version and one is still uploading its files, the update comes from the one that has them all
- A leader portrait that didn't download is fetched again at the next daily check, instead of only after the next new set
- On the web, every open Timtapper tab reloads when a new version takes over, instead of only one (the others lost their files)
- The Windows app reads its pictures and styles from its own program file even after an update has replaced it
- README credits: Material Icons are named with the licence they ship under (CC BY 4.0)

### Changed

- Android: an update from the app is installed the way Android provides for an app updating itself, not opened like a downloaded file, and the app allowed no unencrypted connections (which left 2.3.0 on a blank screen: 2.3.1 again allows them to the phone itself only, where the app draws its screens); this may spare you Play Protect's "Harmful app blocked" warning on later updates
- GitLab's release files are the same ones GitHub's build makes (GitLab no longer builds its own); its free build minutes ran out, which had also kept GitLab Pages on the old site

## [2.2.0] — 2026-12-14

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Android: on a phone whose Android System WebView was never updated (Android 11's own, for one) the app opened blank or without its fonts, icons and pictures, and the leader picker didn't open properly; it now works there too
- Android: the 32-bit APK (armeabi-v7a) is tried on a 32-bit phone and works; an APK no longer carries leftover copies of older builds' files

### Changed

- The Android app targets Android 16 (it was built for Android 14, which Play Protect will warn about on newer phones); it draws edge to edge, clear of the system bars and the keyboard, and the back button keeps working with Android 16's predictive back
- Settings › About shows only the app, its version, the author, Breren, the licence and the links; the fonts, icons, jester, libraries and card-art notices moved to a new **Thanks** section after it

### Added

- A **Simulator** tab: type how many players there are and step a record (4-1, 3-3 …); it shows the top that record finishes in and the ranks it stands for, and every record of as many rounds, best first (tap one to ask about it); the field size and record are remembered

## [2.1.0] — 2026-12-13

### Added

- While you play an event with its number of players set, the event shows which top your Swiss record so far is on track for and the ranks it stands for ("On track for Top 64 · about #20–#94 of 300"), updated with every result

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- The Windows app is styled again: 2.0.0 and 2.0.1 shipped the program without its stylesheets, pictures and fonts (dx keeps them in a folder beside the exe, which neither the portable exe nor the installer carried), so it ran unstyled, and 2.0.1 also stayed blank for 2 seconds at start; the release now carries them inside the exe

## [2.0.1] — 2026-12-13

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- The app shows its own icon again: 2.0.0 showed Dioxus' logo for the Windows program, window and taskbar and on the Android home screen, and the web page had no icon in the tab
- No flash on start: Android showed a white screen with a generic icon, then a frame of the app's text unstyled, and Windows a white window for half a second; the app now opens in the theme's own background and shows only once it is styled

## [2.0.0] — 2026-12-10

### Changed

- The app is now built in Rust: faster start on every platform; your data carries over. Your events, leaders and backups open as they were, and the app opens in the language, theme and light or dark mode you chose
- Windows: the installer (`timtapper-<version>-windows-x86_64-setup.exe`) upgrades a 1.x install in place and keeps your data; the zip is replaced by a portable app (`timtapper-<version>-windows-x86_64-portable.exe`) that installs nothing. On the first start the data folder moves from `%APPDATA%\Your Company\Timtapper` to `%APPDATA%\Breren\timtapper`
- Android: installs over 1.x as an update and keeps your events and settings. The armeabi-v7a APK, for old 32-bit phones, is built but hasn't been tried on one yet; the universal APK covers them too
- Web: opens in about a second, the first visit included, works offline after it, and loads nothing from other sites (1.x fetched its Python engine and graphics from jsDelivr and Google); visitors of the old site move to the new app on their next visit, events and settings included
- Share cards: a long title or leader name shrinks and wraps instead of ending in "…", and a name that is one long word breaks between letters
- The scrollbar follows the theme on Windows
- The README, the user guide (with troubleshooting) and the development guide are rewritten; `docs/design-decisions.md` says why the app was rewritten and how the switch was rolled out

### Added

- An in-app updater on Windows and Android: once a day it asks GitHub and GitLab for a newer release (Settings › Updates; it can be turned off), and installs one only when its signature and BLAKE3 checksum match the release keys built into the app, then restarts into it
- An About section in Settings: the version and build, who makes it, its licence and every bundled licence, each readable in place, and links to the source, releases, changelog and bug reports
- A daily log file in the data folder (`LOG_LEVEL` sets the detail)
- Every release file now comes with a `.b3` checksum and a `.minisig` signature, and the README says how to check them by hand

### Removed

- The Python app and its formats: the Python wheel, the source archive and the Windows zip are no longer released

## [1.5.0] — 2026-10-19

### Added

- Added a quick start to every visit of the web version after the first: it keeps a ready-started copy of its Python engine and its own files in the browser, and is ready in about a second instead of four
- Added background updates to the web version: a new release downloads while you use the app and takes over on a later visit

### Changed

- Made the web version start Python as the page opens instead of once its graphics engine has loaded: a first visit is ready in about 12 s instead of 16 at 18 Mbit/s
- Made the web version download 2.3 MB less on a first visit: its image library and the leader portraits load only when needed
- Added the release date of EB05 to the bundled leader catalogue

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the web version showing no text after an update when the browser had stored a font file badly: each release now asks for its own copy of the fonts
- Fixed the web version waiting up to 4 s for Flutter's unused service worker before starting

## [1.4.0] — 2026-10-14

### Added

- Added an instant start to the web version: the page shows your events, each event's rounds and the Stats and Settings tabs the moment it opens, from a copy the app saves after every change, while the app starts behind it; edits wait for the app ("Opening…"), which takes over on the screen you're on, and *New event* opens the new event as soon as it's ready
- Added a GitLab Pages mirror of the web version at ran-n.gitlab.io/timtapper

### Changed

- Made the web version's first start download the app, Python and Flutter side by side instead of one after another: about 8 s instead of 15 on a fast line
- Dropped the Windows launchers from the web version's Python archive, so every visitor downloads 0.3 MB less

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the web version saving its whole database to the browser's storage after every read, not only after changes

## [1.3.1] — 2026-10-14

### Changed

- Moved the web version to timtapper.breren.com; ran-n.github.io/timtapper now redirects there, and the Codeberg mirror stays at ran-n.codeberg.page/timtapper
- Made the web version start faster: it no longer loads the image library before the first screen, and downloads about 0.5 MB less

## [1.3.0] — 2026-10-13

### Added

- Added a web version that runs in any browser, iPhones included, at ran-n.github.io/timtapper (mirror: ran-n.codeberg.page/timtapper): events are kept in the browser's storage, sharing opens the share sheet or downloads the image, and backups download and import through the browser
- Added a universal Android APK (every chip type in one file) to the release downloads, built with `scripts/build_android.py universal`
- Added an "Open in browser" button to the README
- Added the rendered UI tests on every platform the app ships to: the same flows and snapshot baselines now run on desktop (`-m desktop`), in a browser (`-m web`) and on an Android emulator (`-m android`), against driven builds made with `scripts/build_driven.py`
- Added `scripts/demo_driver.py` (the demo data and driver commands shared by every target), `scripts/driven_main.py` (the entry point of the driven web and Android builds) and `scripts/serve_site.py` (a local stand-in for the static hosts, with the channel the driven builds poll)
- Added platform checks for the desktop and Android builds, matching the web ones: events survive the app being killed, sharing reaches the system's share sheet or save dialog, and a backup restores through the system's own file picker (`scripts/android_phone.py` drives the emulator through adb, booting the generic `generic_phone_api34` AVD when none runs)
- Added a test that the database migrations build exactly the schema the models describe, so a model change without its migration fails before release
- Added a Windows installer (`timtapper-<version>-windows-x64-setup.exe`) next to the portable zip: it installs without an admin prompt, adds a Start-menu entry, an optional desktop shortcut and an uninstaller, and upgrades in place. `scripts/build_windows.py` builds both and leaves out the ~9 MB of debug Python modules flet bundles

### Changed

- Moved the win rate on the event share card up onto the leader code's line, so it no longer sits against the bottom of its box
- Moved the desktop snapshot baselines to `tests/rendered/baselines/desktop/`; web and Android have their own folders beside it
- Raised the test coverage gate to 100% branch coverage

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the leader picker's search hint being cut off on narrow screens (in English on 360 dp phones, in Spanish on any 360 dp screen): it now reads "Name, code or color", beside the search icon
- Fixed the app failing to start when `LOG_LEVEL` names no log level (e.g. `verbose`): it now warns and logs at INFO
- Fixed the web version losing changes without a word when the browser refuses to save them: it now says so and suggests exporting a backup
- Fixed an edit on the event screen that the database fails to write going unreported: it now says the change could not be saved
- Fixed a portrait download that fails mid-write (a full disk) leaving its half-written file in the app's storage
- Fixed restoring a backup looking each leader and set up again for every round and event: a large backup now restores in far fewer queries
- Fixed every start reading the bundled leader list twice
- Fixed Settings showing no brightness mode picked when the saved one isn't System, Light or Dark: it now falls back to System
- Fixed the browser tests (`-m web`) erroring when the rendered web tests ran before them: the whole run now shares one Playwright
- Fixed Android snapshot tests (`-m android`) failing by a few pixels after a display resize or a cold boot: every capture now re-reads the status and navigation bars it is cropped by
- Fixed two leader-update tests failing in `-m live` after the rendered web target: tests that use Playwright now run last, after every asyncio test

## [1.2.1] — 2026-10-13

### Changed

- Shortened the README to a first read with a download button for the latest release; every feature in detail now lives in `docs/FEATURES.md`, and building, testing and the leader catalogue in `docs/DEVELOPMENT.md`
- Retook the README screenshots

### Removed

- Removed every portrait taken from another site: all 138 bundled portraits are now cropped from the card art by `scripts/build_leaders.py`

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the leader portraits that cut off, or missed, the leader's face: all 138 were checked by hand against the full card, each now frames the whole head, and the two-character cards ST12-001 and ST30-001 show both faces
- Fixed the "SAMPLE" watermark showing across the face in 32 portraits: it's now removed before cropping, recovered exactly where it's see-through and painted over from the surrounding art on the 4 cards where it's solid
- Fixed Settings showing 1.2.0 as the app version
- Fixed `scripts/build_android.py apk` rejecting every release APK as unsigned: APKs carry only v2/v3 signatures, which keytool can't read, so they're now checked with the Android SDK's apksigner
- Fixed the leader picker keeping its old order after a round's opponent was changed (or the round made a bye or played again): it lists your most-played opponents first, and now counts the change straight away
- Fixed a leader update stopping halfway when a card image was too large to open safely: that leader's portrait is now skipped and the rest still download

## [1.2.0] — 2026-10-13

### Added

- Added the Dracula (with its Alucard light palette) and Rosé Pine (Main and Dawn) themes
- Added `scripts/build_android.py`: a Google Play bundle or per-ABI APKs signed with the upload key (never the debug key), checked for its certificate and copied into `dist/` with the version in the name
- Added a privacy policy (PRIVACY.md) for the Google Play listing: nothing collected, public card data downloaded only

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the portraits of OP03-022, OP10-099 and ST13-001 to frame their faces
- Fixed a portrait download cut off mid-write counting as downloaded and never being fetched again
- Fixed a damaged downloaded portrait stopping every share card showing that leader from rendering
- Fixed saving a round's kind unchanged switching a best of 3 to that stage's usual best-of
- Fixed an unexpected error in the daily background set check escaping instead of being logged
- Fixed card codes with a trailing newline passing as card codes

### Security

- Fixed backup restore accepting any text as a leader or set code: a crafted file could point portrait lookups outside the portrait folders

## [1.1.0] — 2026-10-13

### Added

- Added each set's English release date, bundled and synced from Limitless TCG; a main set still missing one is asked for again at the daily check

### Changed

- Changed a new event's set from the newest set to the main set out on its date; changing the date moves the set with it unless it was picked by hand

## [1.0.0] — 2026-10-13

### Added

- Added Swiss, top cut and bye rounds: a bye has no opponent, counts as a win in the event standing and shows a jester where a leader would be
- Added best of 3 rounds holding each game's turn order, result and who chose the turn order (higher seed in game 1, then the previous game's loser, overridable); top cut defaults to best of 3 and any round switches between Bo1 and Bo3
- Added a confirmation before a Bo3→Bo1 or played→bye switch drops games holding a result or turn order
- Added the set an event was played in (newest by default) and a dropped flag; placement shows as a bracket ("Top 4 · #3 of 32", "1st place", "Dropped")
- Added a set filter to the events list and stats screen, and leader portraits in the stats leader filter
- Added a game record, per-game turn and die splits and a who-chose-the-turn split to stats; a best of 3 counts once in the match record and byes stay out of win rates and matchups
- Added the leader's portrait to the header of share cards for stats narrowed to one leader
- Added default event names from the type and count ("Local #4"), following a type change until renamed; a new event left unchanged is discarded
- Added a "60 of N leaders — search to find the rest" line when the leader picker's list is cut
- Added backup format version 3 (round kinds, best-of games, set, dropped); version 1 and 2 files still restore
- Added translated backup errors that name the event, round and game at fault
- Added CI on GitHub, GitLab and Codeberg running `scripts/ci.sh` (locked sync, format check, lint, tests with the coverage gate)
- Added golden-image tests for the share cards and rendered baselines for Spanish, Galician, empty, bye and Bo3 screens

### Changed

- Changed event types to Bandai's official tiers: Pirates Party, locals, release event, sealed, Heroines Battle, team battle, Store Championship, Treasure Cup, Flagship Battle, Extra Grand Battle, regional, national and World Championship, plus testing and other
- Changed rounds to stay collapsed unless opened, and an opened round to stay open until closed
- Changed the share card's event name to shrink and wrap onto a second line instead of being cut
- Changed the launcher icon to the bare mark centred in Android's adaptive-icon safe circle, without the name

### Removed

- Removed the "online" event type: stored online events and those in old backups become "other"

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed rendered share cards and exported backups piling up in the temp folder: ones older than a day are deleted
- Fixed saving a share card or backup over an existing file on desktop keeping the old file's contents
- Fixed the database error screen showing in English whatever the chosen language
- Fixed a failed background leader update or backup restore going unreported; both now log and show the error
- Fixed the startup leader check crashing on a last-check time stored without a time zone
- Fixed a leader catalogue entry with a non-text name, colour or set breaking the whole sync
- Fixed a full or read-only portrait cache aborting the portrait download instead of skipping that portrait

## [0.5.2] — 2026-10-12

### Added

- Added a startup report under the "could not open its database" error: app, Python, SQLite, SQLAlchemy and Alembic versions, the database file with its tables and migration stamp, the bundled migration files and the log of the attempt, selectable so it can be copied off a phone

## [0.5.1] — 2026-10-12

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the Android app failing on first start with "no such table: color": the migrations ship compiled, and Alembic skipped them, so no tables were created

## [0.5.0] — 2026-10-12

### Added

- Added rendered UI tests (`uv run pytest -m desktop`, Windows) that drive the real app with real mouse clicks and check the captured pixels: split record badges, type pills, portrait frame bands, die pips, picker dots at 360 dp, tap-to-cycle and colour filtering
- Added whole-screen snapshot tests against approved baselines in `tests/rendered/baselines/`, refreshed with `TIMTAPPER_UPDATE_BASELINES=1`
- Added `scripts/app_driver.py` and `scripts/app_window.py`, which run, capture and click the real app on demo data; `make_screenshots.py` now uses them
- Added widget, portrait-crop and watermark-lift tests, including property-based ones, for the 0.4.0 changes
- Added where you finished and how many played to every ranked event, typed in place on the event screen and shown as "#3 of 32" on its tile; testing sessions have no standings
- Added a search field and a Filters panel (your leader, event type) to the events list, kept while you open an event and come back
- Added the app's logo, framed leader portraits, a placement band and each round's turn order, die roll and result to the share cards
- Added backup format version 2, which carries placement and players; version 1 files still restore
- Added a 99% branch-coverage gate (`uv run pytest --cov`), a `regression` test marker, a golden backup file and rendered baselines for 125% display scaling and Spanish settings at 360 dp

### Changed

- Changed round rows to fit on one line at 360 dp, with a smaller opponent portrait and short names for Donquixote Doflamingo and Eustass "Captain" Kid
- Changed leader names to wrap between words instead of being cut with an ellipsis
- Changed the stats screen's best and worst matchups to a row each, with the record beside the name

### Removed

- Removed draws: the OPTCG has none, so rounds are Win or Loss only; stored draws and draws in old backups become losses

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the event type dropdown clipping "Regional" to "Regiona" at 360 dp
- Fixed "Sistema" wrapping mid-word in the Spanish brightness selector at 360 dp
- Fixed leader names from optcgapi.com keeping a card-code suffix with no set number (e.g. "- P-001") or leading spaces

## [0.4.0] — 2026-10-12

### Added

- Added two-face portraits for cards with two characters: a list of boxes in `scripts/portrait_crops.json` gives each face its own vertical strip, used for ST22-001 Ace & Newgate
- Added `scripts/portrait_overlays.json`, which lists where the card image's "SAMPLE" watermark crosses a face so `build_leaders.py` lifts it off before cropping

### Changed

- Changed the die-roll badge on round rows to a green six-pip die when won and a red one-pip die when lost
- Changed records to show the win-loss record and the win rate as two separate badges on the events list and the stats screen
- Changed event tiles on the Events tab to show the event type as a badge with an icon at the top
- Changed the leader picker's colour filter to a single row of colour dots
- Changed leader portraits to have a border in the leader's colours

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the red Shanks (OP09-001) leader portrait showing only his hair
- Fixed the Belo Betty (OP05-002) leader portrait showing only one eye and her forehead
- Fixed the Ace & Newgate (ST22-001) leader portrait cutting off half of Ace's face and leaving out Newgate

## [0.3.1] — 2026-10-12

### Changed

- Changed the logo from a red card with a gold arc (Spain's flag colors) to a blue card with an orange arc, in the launcher icon, window icon, in-app mark and README wordmark

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the version shown in *Settings → About*, which still read 0.2.0 after the 0.3.0 release

## [0.3.0] — 2026-10-12

### Added

- Added color chips and a set dropdown to the leader picker: a leader must have every selected color, sets run newest first (OP, EB, ST, PRB), and filters reset each time the picker opens
- Added turn order and die roll to every round row next to the result; tapping any of the three cycles its value and saves it without expanding the row
- Added `scripts/make_screenshots.py`, which takes the README screenshots from the real app on a throwaway demo database (Windows only)
- Added screenshots of the events list, an event, the leader picker, stats, settings, the light theme and a share card to the README

### Changed

- Changed the event screen's delete button into a ⋮ menu holding "Delete event", so a destructive action is no longer one tap away
- Changed event tiles to give the event name its own line, with the record pill beside the leader name, so names are no longer cut short
- Changed the README into a fuller overview: grouped features, screenshots and a section on regenerating them

### Added

- The simulator answers for a record: the exact best and worst finish still possible (every result the Swiss pairing rules allow), the likely finish from 300 seeded simulations, a target rank (the cut or a prize threshold) with its status and the record needed from here, and the top cut's path. Rounds, top cut and target are editable; blank follows the Bandai table
- A new `timtapper-standings` model crate: the OMW and OOMW tiebreakers and their order, the rules' Swiss and top-cut table, the exact bounds (checked against brute force for fields of up to 8 players), and the seeded simulation

### Fixed

- Fixed the desktop window ignoring its phone shape and opening at 1280 × 720: the size is now applied before the saved preferences are read

## [0.2.0] — 2026-10-11

### Added

- Added automatic leader updates: once a day at startup the app checks optcgapi.com's set list in the background and downloads leaders and portraits only when a new set is listed, with a short notice when new leaders arrive; failures are logged and retried on the next start
- Added the set ids the bundled list was built from to `leaders.json` (`"sources"`), written by `scripts/build_leaders.py`
- Added a small portrait next to every leader (events list, picker, event, rounds, stats), a 160 px face crop from the card art (sharp at 56 dp on 3× screens); the 138 bundled leaders ship theirs, and *Update leaders* downloads portraits for new ones
- Added `--force` to `scripts/build_leaders.py`, which now also writes the bundled portraits, each cropped around the face set for that card in `scripts/portrait_crops.json` so every portrait shows the leader's face
- Added the app logo: a red card mid-tap with a rising bar chart over the name "timtapper", its "app" highlighted in gold, as the launcher icon; the bare mark shows in the events app bar, on the empty events screen, in *Settings → About* and as the Windows window icon, and the README carries it as a wordmark (`docs/logo.png`); `scripts/make_icon.py` draws them all

### Changed

- Changed the desktop window to open phone-shaped (412 × 892, centred, no smaller than 360 × 640), so the mobile layout looks the same as on a phone
- Changed *Update leaders* and the background check to share one update path, so they can never run at the same time

## [0.1.0] — 2026-10-11

### Added

- Added events (testing, locals, regional, national, online, other) with name, date, own leader and notes, all edited in place
- Added round logging per event: opponent leader, W/L/D result, turn order, die roll, top cut and notes; rounds without a result stay open and don't count in stats
- Added stats screen with overall record, win rate, 1st/2nd and die-roll splits, best/worst matchup (3+ games), recent form and a per-leader matchup table, filterable by own leader and event type
- Added shareable 1080×1350 PNG cards (event result, matchups, overall summary) rendered on-device with Pillow and handed to the share sheet, with a save-dialog fallback on desktop
- Added a bundled catalogue of 138 leaders (up to OP17) and an in-app "Update leaders" action backed by optcgapi.com
- Added JSON backup export and validated, all-or-nothing import
- Added English, Spanish and Galician translations, and system/light/dark themes
- Added a local SQLite database with Alembic migrations applied on every start
- Added `scripts/build_leaders.py` to refresh the bundled leader list and `scripts/make_icon.py` to draw the app icon
