// Offline support with whole-version updates.
//
// Every deploy stamps a new VERSION below (see .github/workflows/pages.yml), so the browser sees a
// changed sw.js and installs the new version's files as one complete set: all of them download,
// or the old version stays. The page then reloads itself onto the new version (see index.html).
// Only same-origin GET requests are handled; GitHub API calls always go to the network.
const VERSION = '__BUILD__';
// Other apps on sankalp.life share this browser cache storage, so only this app's caches
// ("fig-…", the prefix since the first version) are ever deleted.
const PREFIX = 'fig-';
const CACHE = PREFIX + VERSION;

self.addEventListener('install', (e) => {
  e.waitUntil((async () => {
    const page = await fetch('./', { cache: 'no-store' });
    if (!page.ok) throw new Error('index.html: ' + page.status);
    const html = await page.clone().text();
    // the wasm/js/css files that this version's index.html references
    const urls = new Set(['manifest.webmanifest', 'icon.svg']);
    for (const m of html.matchAll(/(?:href|src)="([^"]+)"|'([^']+\.(?:js|wasm|css))'/g)) {
      const u = m[1] || m[2];
      if (u && !u.startsWith('http') && !u.startsWith('data:') && !u.startsWith('#')) urls.add(u);
    }
    const files = await Promise.all([...urls].map(async (u) => {
      const r = await fetch(u, { cache: 'no-store' });
      if (!r.ok) throw new Error(u + ': ' + r.status);
      return [u, r];
    }));
    // nothing is stored until every file has arrived, so a half-downloaded version is never used
    const cache = await caches.open(CACHE);
    await cache.put('./', page);
    await Promise.all(files.map(([u, r]) => cache.put(u, r)));
    await self.skipWaiting();
  })());
});

self.addEventListener('activate', (e) => {
  e.waitUntil((async () => {
    for (const k of await caches.keys()) if (k.startsWith(PREFIX) && k !== CACHE) await caches.delete(k);
    await self.clients.claim();
  })());
});

self.addEventListener('fetch', (e) => {
  const req = e.request;
  const url = new URL(req.url);
  if (req.method !== 'GET' || url.origin !== location.origin) return;
  // the master view (…/master/) is a separate app: leave its pages and files to the network
  if (url.pathname.startsWith(new URL('master/', self.registration.scope).pathname)) return;
  e.respondWith((async () => {
    const cache = await caches.open(CACHE);
    // always this version's own files, so the page, script and wasm can never come from different builds
    const hit = await cache.match(req.mode === 'navigate' ? './' : req, { ignoreSearch: true });
    if (hit) return hit;
    try {
      return await fetch(req);
    } catch (err) {
      if (req.mode === 'navigate') {
        const shell = await cache.match('./');
        if (shell) return shell;
      }
      throw err;
    }
  })());
});
