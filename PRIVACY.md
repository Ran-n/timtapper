<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/13 11:08:24.982110
+ Revised: 	2026/12/27 14:03:56.396864
-->

# Privacy policy

Effective 23 December 2026. Applies to the timtapper app on Android and desktop, and to its web version.

## What timtapper collects

Nothing. timtapper has no account, no analytics, no ads, no crash reporting and no tracking. The developer receives
no data from the app. The one secret timtapper can hold is your Bandai TCG+ session token, and only once you sign in
to Bandai TCG+ (see below).

## What stays on your device

The events, rounds, leaders and settings you enter are stored only in the app's own storage on your device. On Android
uninstalling the app deletes them; on Windows they stay in your user folder (`%APPDATA%\Breren\timtapper\data`) after an
uninstall, so a later install finds them, and deleting that folder deletes them. On Android, if you have Android's own backup turned on (Settings › Google › Backup), Android
also copies them to your Google account, as it does for most apps, and puts them back when you install timtapper
again; timtapper itself never sends them anywhere. In the web version they are stored in that browser's own storage on your device instead, and
clearing the site's data deletes them. To open faster and work offline, the web version also keeps its own files
there; they hold nothing you entered.

**Your Bandai TCG+ session.** Signing in to Bandai TCG+ gives timtapper a session token from Bandai's site. The token
stays on your device only: Windows Credential Manager holds it on Windows, and the Android Keystore encrypts it on
Android, under a key that stays in the system. Neither copy goes into a backup file, the app's database or its log.
Android's own backup doesn't copy it either. The sign-in window keeps no copy of its own: its site storage and its
browser profile are cleared after each sign-in.

**Your TCG+ e-mail, only if you choose it.** Settings › Bandai TCG+ has "Remember my e-mail on this device", off by
default. Only when you turn it on, the e-mail you typed on TCG+'s login is kept, in the same system store as the
session (Windows Credential Manager, or the Android Keystore), so the next sign-in can fill it in. Turning it off forgets
it at once, and signing out forgets it. Your password is never kept.

**Notifications.** With live notices on, Timtapper shows the round and result news as system notifications. Android
asks for the notification permission (`POST_NOTIFICATIONS`) only when you turn the notices on, and a notification
holds the opponent's name. On Windows, the toast needs a Start-menu shortcut named `Timtapper.lnk` in your Programs
folder that names the app; the app writes it there on the first toast, a portable build included. Nothing leaves the
device for a notification.

On Android, while an import runs or a live event is followed, a quiet notification also says so (what is going on, and the
name of the event being imported), and the app keeps working when you leave it. It makes the same Bandai TCG+ requests as
on screen, and stops when that work is over or you swipe the app away.

## Network requests

Apart from Bandai TCG+ (below, and only once you sign in to it), the app downloads public card data. It sends nothing
about you or your matches:

- **optcgapi.com**: the list of leader cards and their card images, used to keep the leader list current.
- **onepiece.limitlesstcg.com**: the release date of each set.
- **raw.githubusercontent.com** (GitHub): timtapper's own short list of new leaders the card data doesn't have yet, and
  their portraits.
- **Bandai TCG+ public search** (only when you open the Upcoming tab, and no sign-in is sent): the search sends the
  place of a store you have played at (its coordinates, which are the store's, never yours), the radius, and the
  dates of the next four weeks to TCG+. Nothing about you is sent with it.
- **api.github.com** and **gitlab.com** (the Windows and Android apps, not the web version): each time you open the
  app and every hour while it stays open (sooner after a check that failed), whether a newer version of timtapper is
  out, and, when you choose to update, its file and signature. The request carries only the app's name and version.
  Turn it off in Settings › Updates ("Check for updates automatically"); a copy that can't open your data still asks,
  since an update may be what opens it.

- **www.bandai-tcg-plus.com** and **api.bandai-tcg-plus.com** (Bandai TCG+; only if you sign in to it): the sign-in
  window opens Bandai's own site, where you sign in with your Bandai Namco account. timtapper reads the session token
  the site keeps on that site and nowhere else. Calls to Bandai's API carry that token, so Bandai can tell they are
  yours; they ask only for your own events, rounds and standings, one call at a time with a pause between them. Bandai's
  privacy policy covers what Bandai does with them. The web version has no sign-in.

**What timtapper reads from Bandai TCG+, and keeps.** Only your own events: the list of events you entered or played,
each event's details, the rounds you played (the opponent's name and member number, the table, the result), the
standings of the events you played (every player's rank, name, member number and record), the final placings, your
registered deck's leader, and your profile (name and member number). The other players' names and member numbers from
the standings and rounds are kept with the event, on your device and in the backup files you make. Timtapper sends
none of it anywhere else. Your name and member number are kept on the device so Settings can show them offline; "Sign
out" clears them, and the imported events stay until you delete them.

**What timtapper sends to Bandai TCG+ on your account.** Only when you tap Enter or Withdraw in Upcoming: the answers to
TCG+'s questions and the entry (or the withdrawal of your entry), each sent once, with the event's id. A failed one is
shown, never sent again. Nothing else is written to your account, and no answer or token is logged.

The web version is itself downloaded from **GitHub Pages** (timtapper.breren.com) or, for the old copies that
no longer update, **Codeberg Pages** (ran-n.codeberg.page) or **GitLab Pages** (ran-n.gitlab.io); after that it runs
entirely in your browser and sends nothing back. Everything it runs comes from that same site; the only other sites it asks are the card-data ones
listed above.

These sites see the request itself, as any web server does (for example your IP address). Their own privacy policies
cover how they handle that.

## Backups and share images

A backup is a JSON file the app writes where you choose. A share image is a picture of your stats that the app hands
to your device's share menu. Neither leaves your device unless you send it somewhere yourself.

## Children

timtapper is not directed at children under 13 and collects no data from anyone.

## Changes

Changes to this policy are published at this address, with a new effective date.

## Contact

Ran# · [ran.hash@proton.me](mailto:ran.hash@proton.me)
