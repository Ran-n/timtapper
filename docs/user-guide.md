<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/13 16:19:34.068656
+ Revised: 	2026/12/27 14:04:09.626920
-->

# User guide

[README](../README.md) · **User guide** · [Development guide](development.md) · [Contributing](../CONTRIBUTING.md) · [Changelog](../CHANGELOG.md)

What every screen does and why it behaves the way it does. New to Timtapper? The README's
[Getting started](../README.md#getting-started) takes five steps; come back here for the details.

[Events](#events) · [Stats](#stats) · [Share images](#share-images) · [Updates](#updates) ·
[In the browser](#in-the-browser) · [Backup](#backup) · [Troubleshooting](#troubleshooting) · [Help](#help)

## Events

Every official One Piece TCG event type is available: Pirates Party, locals, release events, sealed, Heroines
Battle, team battles, Store Championship, Store Treasure Cup (a cup your store runs), Treasure Cup (the
regional-level one), Flagship Battle, Extra Grand Battle, regional, national and World Championship, plus your own
testing sessions and "other".

Each event has a name, a store (where it was held: type it, the stores you have used are offered), date, your leader,
notes, the set it was played in, where you finished and how many played. A TCG+ import fills the store from TCG+'s
organiser (with the TCG+ tag) and leaves the notes to you. The Events search finds an event by its store too.

An event is **in progress** or **finished**. Tap **Finish event** under the rounds when it is over: a finished event
shows a "Finished" tag, takes no new rounds (Add round and Add a bye go) and keeps its rounds editable. **Reopen** brings
them back. Events dated before today finish by themselves when the app opens, unless you reopened them yourself; an
event you reopened stays open until you finish it again.
Standings read the way players say them ("Top 4 · #3 of 32", "1st place", "Dropped"); testing sessions have none.

**Tops you can reach**: while the event is being played, it shows for each top the field is big enough for (256
down to 4, and down to 1st place up to 64 players) whether you can still make it:

- **Guaranteed** and **Out of reach** are exact: they hold whatever results come and however the tiebreakers fall, as long
  as nobody drops.
- **about 71 %** is an estimate, with the record that gets you there under it ("2-1 from here can be enough, 3-0 always
  is"). It simulates the rest of the event from your record. Your own rounds use your win rate over all your matches,
  moved towards 50 % (the fewer you have, the more; the line under the list gives the number used), and a round against someone you have played before also counts your
  record against them. Every other match is a coin flip. The lines under the list say what it rests on.
- Above the list, the best and the worst place you can still finish in.

On the event's day it asks for the number of players if you haven't typed it. The Swiss rounds follow the table under
[Simulator](#simulator); step them when your event plays a different number. Byes count as wins and top-cut rounds don't
count. With a TCG+ standings table the other players start from their real records and tiebreakers, otherwise from round
1. Tap the heading to fold it. It goes once you enter your placement, drop, finish the event or add a top-cut
round.

**Events gathered from Bandai TCG+** carry a small **TCG+** tag beside each field and round that came from TCG+ (the
name, type, date, placement and players, each game's result, its table and opponent's name). A value you change by hand
loses only its own tag and is kept when TCG+ is read again; your own events, and your own changes, carry no tag. Dice
and turn order you enter never remove a result's tag, and never stop TCG+'s results from arriving. Under the
title, "Last updated from TCG+ 2 h ago" says when the event was last gathered.

- **The opponent's name leads**: a round TCG+ gave shows the opponent's name as its title, beside the portrait; under it
  come the leader and the table ("· Table 4"), in smaller muted text. A long name wraps, so the badges keep their
  place. The toggle reads "Round 1, Alex Tester, table 4" to a screen reader.
- **Leader to fill**: a round TCG+ gave has no opponent's leader (TCG+ doesn't tell it). Tap **Leader to fill** under the
  name to pick it in the leader picker, as on any round.
- **Standings**: a collapsed section, when TCG+ gave a table. Open it for the table of the latest round, with a button
  for each round that has one (**R1**, **R2** …). Your row is highlighted; the top rows and the rows around yours are
  drawn, and **Show all** draws the rest (a 1,280-player table folds to about 40 rows). Open or closed, the round picked
  and Show all stay as you left them.
- **Against them**: a round against someone you have played before shows your record and win rate against them.

- **Search and filters**: search the list by name, or narrow it by your leader, event type and set. Filters stay set
  while you open an event and come back.
- **New events** are named after their type and count ("Local #4") and start in the set that was out on their date:
  the newest main booster by then, by English release date (extra boosters, starters and promo packs join the format
  before them). The name follows a type change until you rename it, and a new event you leave without changing
  anything is discarded.
- **Stages**: an event on or after a structure deck's release shows its set with the stage, as in OP18.1 (the structure
  decks ST, counted by release day; extra boosters and promo packs don't count). It follows the date, so changing the date
  changes the stage.
- **Changing the date** moves the set with it, unless you picked the set yourself or left it "Not noted". The date
  can't be blank and its year runs from 2000 to 2100: anything else brings the saved one back, with a message.
- **Placement and players** take whole numbers (placement no higher than the players); anything else is refused with
  a message and the saved number comes back, without moving you out of the field.

## Bandai TCG+

Timtapper can read your events from Bandai TCG+ (the official app's events, pairings and results). It reads them and
never enters a result on TCG+; it enters or withdraws you from an event only when you tap Enter or Withdraw. On Windows and Android only; the web version doesn't have it.

- **Your account:** signed in, Settings › Bandai TCG+ shows one card: your initial in a circle, your name, your member
  number, the "Live notices" switch, "Remember my e-mail on this device", and a small "Sign out". Sign out asks first,
  and says your imported events stay. The Events top bar has a small button with the same initial (or a cloud icon when
  the name isn't known offline); tap it for From TCG+, whose top bar shows the name.
- **Sign in:** Settings › Bandai TCG+ › "Sign in to Bandai TCG+". A TCG+ window opens straight on the login, and its
  one line says "Sign in with your Bandai Namco ID. This window closes by itself." Use your Bandai Namco ID e-mail and
  password; the window closes by itself once you are in. Your name and member number then show in Settings. The sign-in
  stays on this device (Windows Credential Manager, or the Android Keystore), never in a backup. "Sign out" forgets it;
  the events you imported stay.
- **Google or Apple sign-in doesn't work inside the app:** TCG+ refuses those inside an app, so the window stops and says
  so. Use your Bandai Namco ID e-mail and password instead.
- **Remember my e-mail on this device:** off by default, in Settings › Bandai TCG+ once you are signed in. On, the next
  sign-in fills in your e-mail (your password is never kept). Off, the e-mail is forgotten at once.
- **Upcoming:** From TCG+ has two tabs, "Your events" and "Upcoming". Upcoming lists the One Piece events of the next four
  weeks near the store you play at most (the search centres on the stores of your imported events). "Search around"
  chooses another of those stores, and the radius (5, 10, 25 or 50 km; 25 by default) is one tap. Each row shows the
  date and time, the store, the fee, the places (when TCG+ shows them) and whether entry is open, a lottery, full,
  opens later, or you are entered already. Enter opens TCG+'s questions under the row: answer them, then Enter this event
sends your answers once and shows TCG+'s answer (You're in, the waiting list, or the reason it turned you down). Withdraw
asks first and then withdraws you; when the app has no way to withdraw you, it opens the event's TCG+ page instead.
A question the app can't answer (follow-up questions, an unknown kind) opens the TCG+ page too.
- **Your list:** Events › "From TCG+" shows the list you last saw at once, even offline, with "Updated" and the time.
  It then refreshes behind it: new events come to the top. Older past events load as you scroll to the end, or with
  "Load older events"; "That's all" means there are no more.
- **Import one:** Events › "From TCG+" lists your events, newest first. "Import" stores one with its rounds, results,
  placing and the final standings. "Open" goes to an imported event.
- **Possible duplicates:** an event imported from TCG+ and an event you added by hand on the same day may be the same
  event made twice (from before the merge existed). Both cards then show a small "Possible duplicate" tag. Open the
  imported event's ⋮ menu and pick **Merge with an event I added by hand…**: the hand-made events of that day are listed
  with **Merge** and **Not the same**. Merge makes them one event as described below and Undo (From TCG+) brings both
  back; **Not the same** keeps the two apart, remembers it, and removes the tag. The tag also goes once they are merged.
  A merge made this way lands you on the hand-made event, with **Undo merge** at the top of its screen: it puts both
  events back as they were, and goes when you leave that screen (From TCG+ keeps its own Undo).
- **Import all and events you may already have:** an event of a day on which you have a hand-made event is not
  imported by Import all. It is listed under **Check these** at the top of From TCG+; import it there to get the
  merge question, as above. Import all's progress line ends with "· N to check" when N events were set aside, while
  it runs and when it finishes, so you know how many are waiting there.
- **Merge with an event you added by hand:** if you already added the event by hand on the same day, "Import" asks
  "You already added this event by hand. Merge them?" with each such event's name, date, leader and rounds, and what
  a merge changes (a round whose result differs, a round that is added). **Merge** makes the hand-made event the TCG+
  one: it keeps its id, so its share images and filters still point at it. What you filled in stays yours (its
  notes, leader, opponent, dice and turn order, and anything you typed on a round); the rest takes TCG+'s values. A
  result TCG+ gives wins over yours where they differ. Rounds you added by hand that TCG+ doesn't have stay. **Keep
  both** imports it as a new event beside yours. After a merge, **Undo merge** puts the hand-made event back as it was
  (it stays until you leave the From TCG+ screen).
  TCG+ doesn't say which set an event was played in, so Timtapper gives it the set its date falls in, as it does for an
  event you enter by hand. Change it on the event like any other field; a set you change is kept on every refresh, and
  events imported before this version get their set the first time the app opens.
- **Import all:** the same screen, "Import all". It runs in the background while Timtapper is open, one event at a
  time with a pause, and shows its progress. "Cancel" stops it before the next event, "Resume" carries on. A stop says
  why in words: TCG+ blocked the calls, the sign-in expired (sign in again, then Resume), TCG+ couldn't be reached, or
  the device couldn't keep the progress. Nothing is imported until you press Import all. You can leave the app
  meanwhile: see **Out of sight** below. A lost connection is tried again every minute, and if you close the app in the
  middle, the import carries on by itself the next time you open it.
- **Today's events by themselves:** while you are signed in, Timtapper reads your entered TCG+ events at start-up and
  every 15 minutes. An event starting today is imported without you doing anything, from any screen; if a hand-made
  event of that day may be it, Timtapper doesn't import it but says "Your TCG+ event today may already be here: merge?"
  (answer it under Events › "From TCG+"). Open Timtapper when you get to the event, so it finds it.
- **Out of sight (Android):** an import, and following a running event, go on when you switch to another app or turn the
  screen off (an event from an hour before it starts). While they do, Android shows a quiet Timtapper notification,
  which goes when the work is over. Two things stop them: swiping Timtapper away from the recent apps closes it, and
  Android 15 and later pause an app after six hours out of sight, which a notification tells you; opening Timtapper
  starts both again. Some phones stop apps to save battery whatever they are doing: if yours does, set Timtapper's
  battery use to unrestricted in the phone's settings.
- **Events update by themselves:** there is nothing to press. A past event is read again the next time the app is open,
  and then every day for a week, since results can still be corrected, and later when you open it, at most once a day.
  What you changed is kept, but a round you delete that TCG+ still has comes back. "Last updated from TCG+" on the event
  says when. Every running event of today is read every three minutes,
  whatever screen is open, and Timtapper says in a notice when a round is paired and when the event has ended;
  the event screen shows "Following live" while it is followed. With live notices on (Settings › Bandai TCG+), the same news also comes as a system notification when you're in
  another app (never twice while you're looking at Timtapper): a Windows toast, or an Android notification (tap it to
  open the app). On Android 13 and later, the first running event you follow (or an Import all, or turning the live notices on) asks for
  permission to show notifications; if the permission is refused, or notifications are off for Timtapper in the
  phone's settings, Settings says so and the notices stay in the app.

**What is automatic and what stays yours.** TCG+ gives the event, its date, type, store and players, each round's
table and result, the opponent's name, and the standings. Timtapper fills those in and marks them as gathered from TCG+.
Your own leader is filled in automatically only when the event has deck registration (Regionals and up), from the deck
you registered. The opponents' leaders, the die roll and the turn order are not on TCG+: those stay yours to pick, as
"Leader to fill" on the rounds. A field you change on an imported event is yours, and a refresh never overwrites it.


Each round is **Swiss**, **top cut** or a **bye** (no opponent, an automatic win, shown with a jester where a leader
would be).

- **Swiss** rows show die roll, turn order and result; tap any of them to cycle it. The die shows a green six when
  you won the roll, a red one when you lost it.
- **Top cut** is a **best of 3**: the row keeps its round number, shows the score and lists each game with its own
  turn order, result and who chose the turn order. That's filled in for you (the higher seed in game 1, then whoever
  lost the game before) and tappable for events that do it differently.
- Any round can switch between best of 1 and best of 3. A switch that would drop games holding a result or turn order
  (best of 3 to 1, or a played round to a bye) asks first.
- Results are W/L only: the OPTCG has no draws.
- An event holds up to 64 rounds; past that, Add round and Add a bye are greyed out.
- An open round has an **Opponent's name** field (not on a bye): type the name you played and leave the field to save it.
  Typing offers the names you have played before, the most played first; capitals don't matter (type "alex" for
  "Alex Tester"). The name shows as the round's title and counts in Stats › Opponents. A name
  Bandai TCG+ gave carries its TCG+ tag until you change it; a refresh from TCG+ then keeps your name.
- Everything is edited in place, with no forms. Round notes show on the row. Rounds stay collapsed until you open one,
  and an open round stays open until you close it, also after you leave the event or restart the app (for your last 30
  events).

With a keyboard, round type and best-of are one stop for Tab each; the arrow keys (and Home and End) move between
their choices. The same goes for Settings › Look's mode. On Android, back closes an open menu, question or leader
picker before it leaves the screen. In the leader picker the first back closes only the
keyboard, and the next one the picker.

## Leader picker

Search by name, code or color, then narrow by color dots (a leader must have every color you select) and by set. The
opponents you face most come first. The list shows 60 at a time and says how many more a search would find. The
search, dots and set stay as you left them the next time you open the picker, also after a restart. Picking a leader
clears the search, so filling round after round needs no clearing; a search you close without picking is kept.

## Stats

Three views, and the tab opens on the one you left:

- **Overview**: your win rate, record (a best of 3 counts once; byes stay out), events and recent form; then, per game,
  going 1st against 2nd, won against lost die roll and who chose the turn order, with the games and byes; then your
  best and worst matchup (3+ matches; no worst when it would win as often as the best).
- **Matchups**: your record against each leader, going first and second too.
- **Opponents**: your record and win rate against each person, and the day you last played. A person is one row even
  when the name is spelt differently, and imported rounds recognise them by their TCG+ member number. A tap opens their
  rounds in place (their leader, the event, the result), and a tap on a round opens its event. Names stay on this
  device: they are not on share cards.

Matchups and Opponents have a **search**, an order (**Most played**, **Best win rate**, **Worst win rate**, and **Most
recent** for people) and **Minimum matches**, which leaves out the ones you have hardly played: a 1-0 is a 100 % that
says little. The order and the minimum are remembered.

The row of filters on top narrows all three views: **Your leader** (the leader picker, "All leaders" first), **Event
type** and **Set**. One that is on is filled and shows its value, a line under them says how many of your events count,
and the cross clears them. A set that structure decks came out during lists its stages under it: OP18.1 is the stage
after the structure decks of OP18 (ST37 and ST38, out on 2026-12-18), OP18.2 the next. OP18 picks every stage of OP18;
OP18.1 only that stage.

## Simulator

Type how many **players** there are. The **Swiss rounds** fill in from the table below; type your own if the event plays
a different number (another number of players brings the table's rounds back).

- **Where each record finishes**: every final record, with the top it is sure of, the percentage of the field it
  finishes in and its places (4-1 of 32 players: Top 8, top 19 %, #2–#6). The places are exact, by wins only: tiebreakers
  decide the place inside each range, and the percentage is that of its worst place.
- **From a record so far**: step the wins and losses you have, and see which tops you can still reach, as on an
  event's page. In an event of your own, use the event's page: it knows your record, the round's opponent and the
  standings.

A record that can't happen, or a field too big for the exact answer (thousands of players over many rounds), says so
instead.

Swiss rounds and top cut by registered players (Bandai Tournament Rules Manual, October 2025):

| Players | Swiss rounds | Top cut |
| ------- | ------------ | ------- |
| 4–8 | 3 | none |
| 9–16 | 4 | 2 |
| 17–32 | 5 | 4 |
| 33–64 | 6 | 8 |
| 65–128 | 7 | 8 |
| 129–256 | 8 | 16 |
| 257–512 | 9 | 16 |
| 513–1024 | 10 | 32 |
| 1025–2048 | 11 | 32 |

The field size, rounds and record are remembered; a value that isn't usable is refused with a message
(an empty field clears it).

## Share images

1080×1350 PNG cards rendered on-device for an event, a matchup or your overall summary, with the app's logo and each
leader's portrait framed in its colors.

- Stats narrowed to one leader carry that leader's portrait in the header.
- The event card puts your placement in a band of its own and shows each round's turn order, die roll and result.
- A long event name shrinks and wraps onto a second line rather than being cut.
- Android opens the system share sheet; desktop shows a save dialog.
- On Android the card or backup handed to the share sheet is kept in the app's own cache only until the next share
  replaces it.

## Look and language

- **Themes**: Gruvbox (default), Catppuccin, Dracula, Nord, Rosé Pine, Solarized, Tokyo Night and Classic, each with a
  light and a dark palette. Follow the system (it changes with the phone's or computer's dark mode, even with the app
  open) or force light or dark. Typeset in Poppins.
- **Languages**: English, Español, Galego, each with its flag. Change it at the top of **Settings**.
- **Desktop**: the window opens phone-shaped (412 × 892), so the layout matches a phone; resize it freely down to
  360 × 640.

## Leader catalogue

Every leader released so far ships with the app, each with a small portrait cropped from its card art, so it works offline.

Leaders that site doesn't have yet come from Timtapper's own list, read by the same daily check and the same button, so
they need no new version of the app.

Is a leader too new to be listed? Pick **Other leader**, always at the end of the list whatever you search or filter,
and change it to the real one when that arrives. In your stats everything played against it counts as one matchup, which
is never shown as your best or worst.

New sets arrive on their own. Once a day, at startup, the app asks [optcgapi.com](https://optcgapi.com) for its list
of sets (a few KB) and downloads leaders and portraits only when a new set is listed. Each set's English release date
comes from [Limitless TCG](https://onepiece.limitlesstcg.com/cards) (optcgapi.com has none) during that same update,
and is asked for again at each daily check while a main set still lacks one. Failures are logged and retried on the
next start. *Settings → Update leaders* forces a refresh.

Leaders downloaded this way get a default upper-middle crop until a release ships their hand-framed portraits (see
[development guide](development.md#leader-catalogue-and-portraits)).

## Updates

The Windows and Android apps update themselves. Each time you open one, and every hour while it stays open, it asks
GitHub and GitLab whether a newer version is out; the request carries only the app's name and version.
A new version shows as a banner at the top of every screen, staying in view as you scroll: *Update and restart*
downloads it, *Skip this version* stays quiet until a newer one, and × hides it until the next start.

Nothing is installed unless it is genuine: the app first fetches the file's checksum and its signature, checks that
the signature is by timtapper's release key and names this exact version and file, and only then downloads the file
and checks its bytes against both. On Windows the program is replaced and starts again; on Android the update goes to
Android's own installer, which asks you (the first time, Android asks you to allow timtapper to install apps).

On Android, versions 2.4.0 and 2.5.0 can't download their updates: *Update and restart* says "the file couldn't be
saved". Install 2.5.1 or later once from the release page (https://github.com/Ran-n/timtapper/releases/latest);
your events and settings stay, and the updates after it install from the app again. If Android says *Harmful app
blocked*, see "Android warns the app may be harmful" in the [README](../README.md).

*Settings → Updates* shows the version, the last check, *Check now* and the switch for the automatic check. A copy built
from source never checks: update it with `git pull` and a new build. The web version updates itself when you reload. A copy
installed from Google Play is updated by Google Play: it never checks by itself, and *Settings → Updates* says so.

If timtapper meets data saved by a newer version (after you went back to an older one), it checks for an update at
once, so the banner offers the version that can open it. If that check fails (you're offline, for one), the banner says
why and has *Try again*, and the app keeps asking by itself. Whenever timtapper can't open its data, that screen also has
*Check for updates now*.

## In the browser

The same app runs in any modern browser at [timtapper.breren.com](https://timtapper.breren.com/), iPhones
included. Nothing is sent anywhere: the app runs in the page itself. The old copies at ran-n.codeberg.page/timtapper and
ran-n.gitlab.io/timtapper no longer update: if your events are there, export a backup and import it here.

- **Your data stays in that browser.** Events are saved to the browser's storage after every change and come back on
  the next visit. Clearing the site's data, or a private window, deletes them: export a backup now and then. If the
  browser refuses a save (its storage is full, say), the app tells you, so you can export a backup before leaving.
- **Sharing** opens the device's share sheet where the browser supports it, and downloads the image otherwise.
  Backups download the same way, and *Import backup* opens the browser's file picker.
- **New sets**: the daily check works as in the app, but Limitless TCG doesn't let other sites read its pages, so a
  new set's release date only arrives with the next release of timtapper.
- **Opens in about a second**, the first visit included, and works offline after it: the browser keeps the app
  (about 8 MB, leader portraits included). A new version arrives in the background and takes over on a later visit.
- **A link to a screen** (an event, Stats) opens the app on that screen.

## Backup

Export every event to a JSON file and restore it on any install. The format is versioned: every older backup still
restores.

## About

Settings › About says which version you run and which build it is (a release for your platform, or built from
source), who makes the app (Ran#, published by Breren), that it is fan-made and not affiliated with Bandai, its
licence, readable in place, and links to the source code, the releases, the changelog and where to report a problem.
Tap the logo there, or anywhere else, and the champion cheers; double-tap it to see him full screen, and tap beside him,
the close button, Escape or Back to close it.

Under **Read the licence**, after the app's own, are the licences of what it uses that isn't its own: the Poppins font,
Material Icons, the bye's jester (Microsoft's Fluent Emoji) and the Rust libraries; and the notices that leader portraits
are crops of the official card art and that leader data comes from optcgapi.com.

## Logs

The Windows and Android apps keep a log of what they did, a file a day for the last week, to attach to a bug report.
On Windows it is in `%APPDATA%\Breren\timtapper\data\logs` (paste that into File Explorer's address bar). It never
holds what you typed (the names of events and players, your searches), and the folders it names start from `~`,
your home folder, so your account name isn't in it. Set `LOG_LEVEL=debug` before starting the app for more detail.

## Troubleshooting

| What you see | What to do |
|--------------|------------|
| A new set is out but its leaders are missing | The app checks once a day when it starts, and a set's leaders arrive when optcgapi.com lists them. **Settings › Update leaders** checks now. Until then, pick **Other leader** at the end of the list. |
| "Could not update leaders." | The app is offline or the card site is down; it tries again at the next start. Your events are untouched. |
| "This copy was built from source." in **Settings › Updates** | Copies built from source never check for updates: `git pull` and build again. |
| "The download of Timtapper … didn't match its checksum" or "… isn't signed with Timtapper's release key, so it wasn't installed" | Nothing was installed. Try again later; if it keeps happening, report it (below): a download was changed on its way. |
| "Timtapper … was handed to Android's installer" but nothing was installed | Android's confirmation was cancelled or closed: tap **Try again**. |
| An update failed and "this device reported an error (the details are in the log)" | The details are in the app's log (see [Logs](#logs)); include it when you report it. |
| "Your data was saved by a newer version of timtapper. Update timtapper to open it." | You went back to an older version. Install the newest one (the update banner offers it) to open the data. |
| "Timtapper … is installed, but it couldn't start: …" | The update is already in place. Close Timtapper, then start it yourself. |
| "timtapper could not open its database." | Another copy of Timtapper (the installed and the portable one, say) may hold your data: close it, then start Timtapper again. In the browser, reload the page. |
| "Your settings file couldn't be read …" or "Timtapper couldn't read its settings file …" | Timtapper started with the default settings. A file it couldn't read is kept beside the settings (its name is in the message); your choices of language, theme and mode may need making again. If the message says the file couldn't be read, close any other copy of Timtapper and start it again. |
| In the browser, your events are gone | The browser's site data was cleared, or it was a private window. Import your last backup (**Settings › Import backup**). |
| In the browser, "Timtapper is open in another tab" | Only one tab opens your data, so two can't overwrite each other: close the other tab (or window) with Timtapper, then reload this one. |
| In the browser, "Could not save to this browser's storage" | The browser's storage is full or refused the write. Export a backup at once, then free some space. |
| Windows says it "protected your PC" | Timtapper is not code-signed for Windows: choose **More info › Run anyway**. |
| On Android, Timtapper stays on its start screen after you swiped it away and opened it again at once | You have 2.7.0 or older; later versions fix this. Swipe it away once more, wait about two seconds and open it. Your data is safe. |
| **From TCG+** loads slowly on every visit, **Import** seems to do nothing, or dice you enter on a best-of-three stop its later results | You have 2.6.0; 2.7.0 fixed these. Update in **Settings › Updates**. |
| An imported event's standings show no names, or it has no set | Fixed in 2.7.0: update. The set is filled in when the app opens, and the names come by themselves while you are signed in to TCG+ (one event at a time). A single "Hidden player" is someone whose name TCG+ hides. |
| You imported an event you had already added by hand, and now it's there twice | Open the imported event's ⋮ menu and pick **Merge with an event I added by hand…** (see [Bandai TCG+](#bandai-tcg)). |

**Collecting a log for a report:** the Windows and Android apps keep a log a day for the last week (see
[Logs](#logs)). On Windows, close the app, start it again from a command prompt with `set LOG_LEVEL=debug` first, do
what went wrong, and attach the newest file from `%APPDATA%\Breren\timtapper\data\logs`. Look through it first:
it never holds what you typed, nor your account name.

## Help

Report a problem or ask a question on [GitHub](https://github.com/Ran-n/timtapper/issues) or
[GitLab](https://gitlab.com/Ran-n/timtapper/-/issues);
[CONTRIBUTING.md](../CONTRIBUTING.md#reporting-bugs) says what to include. **Settings › About** links there too.
