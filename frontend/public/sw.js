const CACHE_NAME = 'pases-jardines-v2';
const CORE_ASSETS = [
  '/',
  '/index.html',
  '/manifest.webmanifest',
  '/favicon.svg',
  '/icons/icon-192.png',
  '/icons/icon-512.png',
  '/icons/icon-maskable-512.png',
  '/icons/apple-touch-icon.png',
];

async function precacheAppShell() {
  const cache = await caches.open(CACHE_NAME);
  await cache.addAll(CORE_ASSETS);

  try {
    const indexResponse = await fetch('/index.html', { cache: 'reload' });
    if (!indexResponse.ok) return;
    await cache.put('/index.html', indexResponse.clone());
    const html = await indexResponse.text();
    const assetUrls = Array.from(
      html.matchAll(/(?:src|href)="(\/assets\/[^"]+)"/g),
      (match) => match[1],
    );
    await Promise.all(
      assetUrls.map((url) => cache.add(url).catch(() => undefined)),
    );
  } catch {
    // La instalacion de la PWA no debe fallar si un asset opcional no responde.
  }
}

self.addEventListener('install', (event) => {
  event.waitUntil(precacheAppShell().then(() => self.skipWaiting()));
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(keys.filter((key) => key !== CACHE_NAME).map((key) => caches.delete(key))),
      )
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;

  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  if (
    url.pathname === '/ws' ||
    url.pathname.startsWith('/socket.io') ||
    url.pathname === '/sw.js' ||
    url.pathname === '/api' ||
    url.pathname.startsWith('/api/')
  ) {
    return;
  }

  // Network-first para HTML, JS y CSS: garantiza que las actualizaciones se vean de inmediato.
  event.respondWith(
    (async () => {
      try {
        const response = await fetch(request);
        if (response.ok) {
          const cache = await caches.open(CACHE_NAME);
          const key = request.mode === 'navigate' ? '/index.html' : request;
          await cache.put(key, response.clone());
        }
        return response;
      } catch {
        const cached = await caches.match(request);
        if (cached) return cached;
        if (request.mode === 'navigate') {
          return (
            (await caches.match('/index.html')) ||
            (await caches.match('/')) ||
            Response.error()
          );
        }
        return Response.error();
      }
    })(),
  );
});
