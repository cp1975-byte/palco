// Keeps the whole app in the browser, so that it opens without internet. A new version is
// fetched in the background and used the next time Palco is opened.
const VERSION = "palco-d61e0261b1cd3c59"; // (packaging/web/make-web.sh)
const FILES = ["./", "palco.js", "manifest.webmanifest", "icon-180.png", "icon-192.png", "icon-512.png", "pkg/palco.js", "pkg/palco_bg.wasm"];

self.addEventListener("install", (e) => e.waitUntil((async () => {
  const c = await caches.open(VERSION);
  // straight from the site: never half of an old version from the browser's own cache
  await c.addAll(FILES.map((f) => new Request(f, { cache: "reload" })));
})()));

// the person chose to use it now (Palco asks)
self.addEventListener("message", (e) => { if (e.data === "now") self.skipWaiting(); });

// (only once no page uses the old version any more)
self.addEventListener("activate", (e) => e.waitUntil((async () => {
  for (const k of await caches.keys()) if (k !== VERSION) await caches.delete(k);
  await clients.claim();
})()));

self.addEventListener("fetch", (e) => {
  if (e.request.method !== "GET" || new URL(e.request.url).origin !== location.origin) return;
  e.respondWith((async () => (await (await caches.open(VERSION)).match(e.request, { ignoreSearch: true })) || fetch(e.request))());
});
