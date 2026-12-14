/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/06 23:36:35.691630
+ Revised: 	2026/12/14 19:38:46.558802
*/

// Puts the web release's service worker (sw.js) in place; packaging/web/build.py adds this to index.html, with the
// worker's absolute URL in the script's `data-sw` (the router's paths, /timtapper/event/5, aren't the site folder).
//
// Registered only once the app has drawn its first screen: installing fetches the build's files, and on a first visit
// the page is still fetching those same files before that. A worker that installed on an earlier visit and is waiting
// (a new build) takes over as the page opens, which then reloads once, from the new build's cache. Every other open
// tab of the site reloads with it: the new worker drops the old build's cache, which those tabs still read from.
(() => {
  "use strict";
  if (!("serviceWorker" in navigator)) return;
  const sw = navigator.serviceWorker;
  const url = document.currentScript.dataset.sw;

  // a page the worker didn't serve (a first visit) has nothing old to lose when one takes over
  if (sw.controller) sw.addEventListener("controllerchange", () => location.reload(), { once: true });

  sw.getRegistration().then((registration) => {
    if (!registration || !registration.waiting || !sw.controller) return;
    registration.waiting.postMessage("activate");
    console.log("timtapper: a new version is ready, reloading");
  });

  function register() {
    sw.register(url).then(
      () => console.log("timtapper: service worker registered"),
      (error) => console.error("timtapper: service worker not registered:", error)
    );
  }

  const main = document.getElementById("main");
  if (!main || main.childElementCount > 0) return register();
  const drawn = new MutationObserver(() => {
    if (main.childElementCount > 0) {
      drawn.disconnect();
      register();
    }
  });
  drawn.observe(main, { childList: true });
})();
