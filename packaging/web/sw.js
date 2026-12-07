/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 23:36:35.661491
+ Revised: 	2026/12/06 23:36:35.661491
*/

// The web release's service worker: keeps this build's files and serves them from there, so a repeat visit opens
// without asking the host and works offline (GitHub Pages lets browsers keep a file only 10 minutes, then every one is
// asked for again).
//
// packaging/web/build.py writes BUILD above this: the build's id (a digest of its files) and the files to keep. Every
// file the page asks for comes from this build's cache, the page itself too, so one visit never mixes two builds.
// A new build's worker fills its own cache as it installs, then waits; the next visit's page has it take over and
// reloads once (register.js), from that cache.
//
// It sits where the Python app's worker did (`sw.js` beside index.html), with the same cache prefix and the same
// "activate" message, so a visitor of the Python site moves to this one like to any new build; activating also drops
// the Python app's own cache (its saved Python start, `timtapper-python`). The data lives in IndexedDB, never here.
"use strict";

const SITE = "timtapper-site-";
const PYTHON = "timtapper-python";
const CACHE = `${SITE}${BUILD.id}`;
const INDEX = new URL("./", self.location).href;

self.addEventListener("install", (event) => {
  // no-cache: the browser may still hold the previous build's files; an unchanged one costs a 304, not a download
  event.waitUntil(
    caches.open(CACHE).then((cache) => cache.addAll(BUILD.files.map((f) => new Request(f, { cache: "no-cache" }))))
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      for (const key of await caches.keys()) {
        if ((key.startsWith(SITE) && key !== CACHE) || key === PYTHON) await caches.delete(key);
      }
      await self.clients.claim();
    })()
  );
});

self.addEventListener("message", (event) => {
  if (event.data === "activate") self.skipWaiting();
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== self.location.origin || !url.href.startsWith(INDEX)) return;
  const page = request.mode === "navigate";
  // a page the router names (/timtapper/settings) is the app's one page
  event.respondWith(respond(request, page));
});

async function respond(request, page) {
  const cache = await caches.open(CACHE);
  const kept = await cache.match(page ? INDEX : request);
  if (kept) return kept;
  const response = await fetch(request);
  // what the build didn't list but the app asks for: kept as this build's from now on
  if (!page && response.ok && response.type === "basic") await cache.put(request, response.clone());
  return response;
}
