<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/13 11:08:24.982110
+ Revised: 	2026/12/20 17:52:52.254297
-->

# Privacy policy

Effective 20 December 2026. Applies to the timtapper app on Android and desktop, and to its web version.

## What timtapper collects

Nothing. timtapper has no account, no analytics, no ads, no crash reporting and no tracking. The developer receives
no data from the app.

## What stays on your device

The events, rounds, leaders and settings you enter are stored only in the app's own storage on your device. On Android
uninstalling the app deletes them; on Windows they stay in your user folder (`%APPDATA%\Breren\timtapper\data`) after an
uninstall, so a later install finds them, and deleting that folder deletes them. On Android, if you have Android's own backup turned on (Settings › Google › Backup), Android
also copies them to your Google account, as it does for most apps, and puts them back when you install timtapper
again; timtapper itself never sends them anywhere. In the web version they are stored in that browser's own storage on your device instead, and
clearing the site's data deletes them. To open faster and work offline, the web version also keeps its own files
there; they hold nothing you entered.

## Network requests

The app downloads public card data. It sends nothing about you or your matches:

- **optcgapi.com**: the list of leader cards and their card images, used to keep the leader list current.
- **onepiece.limitlesstcg.com**: the release date of each set.
- **raw.githubusercontent.com** (GitHub): timtapper's own short list of new leaders the card data doesn't have yet, and
  their portraits.
- **api.github.com** and **gitlab.com** (the Windows and Android apps, not the web version): once a day, whether a
  newer version of timtapper is out, and, when you choose to update, its file and signature. The request carries only
  the app's name and version. Turn it off in Settings › Updates ("Check for updates automatically").

The web version is itself downloaded from **GitHub Pages** (timtapper.breren.com), **Codeberg Pages**
(ran-n.codeberg.page) or **GitLab Pages** (ran-n.gitlab.io); after that it runs entirely in your browser and sends
nothing back. Everything it runs comes from that same site; the only other sites it asks are the card-data ones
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
