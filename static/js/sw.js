/* Keeps the offline play page usable without a connection. No personal pages are cached. */
const CACHE = "bq-offline-v32";
const SHELL = [
  "/offline", "/static/css/app.css", "/static/css/multiplayer.css", "/static/css/view3d.css",
  "/static/css/fonts.css", "/static/css/reset.css", "/static/css/variables.css", "/static/css/typography.css",
  "/static/css/layout.css", "/static/css/components.css", "/static/css/utilities.css", "/static/css/settings.css",
  "/static/css/sidebar.css", "/static/css/motion.css", "/static/css/theme.css", "/static/css/light.css", "/static/css/palettes.css", "/static/css/responsive.css",
  "/static/js/boot.js", "/static/js/app.js", "/static/js/sfx.js", "/static/js/fireworks.js", "/static/js/mp/rules.js", "/static/js/mp/chessboard.js", "/static/js/mp/boardfx.js", "/static/js/mp/boards.js", "/static/js/mp/offline.js",
  "/static/fonts/inter-latin.woff2", "/static/fonts/plus-jakarta-sans-latin.woff2", "/static/icons/logo.svg",
  ...["chess", "ludo", "checkers", "reversi", "dots", "gomoku", "four", "tictactoe"].map((g) => `/static/icons/${g}.svg`),
];
self.addEventListener("install", (e) => e.waitUntil(caches.open(CACHE).then((c) => c.addAll(SHELL)).then(() => self.skipWaiting())));
self.addEventListener("activate", (e) => e.waitUntil(
  caches.keys().then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k)))).then(() => self.clients.claim())));
self.addEventListener("fetch", (e) => {
  if (e.request.method !== "GET") return;
  const url = new URL(e.request.url);
  if (url.origin !== location.origin) return;
  /* Network first, so updates always win; the cache is the fallback. */
  e.respondWith(fetch(e.request).then((response) => {
    if (response.ok && SHELL.includes(url.pathname)) {
      const copy = response.clone();
      caches.open(CACHE).then((c) => c.put(url.pathname, copy));
    }
    return response;
  }).catch(async () => (await caches.match(url.pathname))
    || (e.request.mode === "navigate" ? caches.match("/offline") : Response.error())));
});
