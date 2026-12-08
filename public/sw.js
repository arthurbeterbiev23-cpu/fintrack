// Service worker FinTrack: hanya cache aset statis dan halaman offline.
// Halaman yang butuh login tidak pernah disimpan agar data tidak bocor.
const CACHE = "fintrack-v1";
const OFFLINE = "/offline.html";
const PRECACHE = [OFFLINE, "/manifest.webmanifest", "/icons/icon-192.png"];

self.addEventListener("install", (event) => {
    event.waitUntil(
        caches
            .open(CACHE)
            .then((cache) => cache.addAll(PRECACHE))
            .then(() => self.skipWaiting()),
    );
});

self.addEventListener("activate", (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key))))
            .then(() => self.clients.claim()),
    );
});

self.addEventListener("fetch", (event) => {
    const request = event.request;

    if (request.method !== "GET") return;

    const url = new URL(request.url);
    if (url.origin !== location.origin) return;

    // Navigasi: selalu ke jaringan; kalau offline tampilkan halaman offline.
    if (request.mode === "navigate") {
        event.respondWith(fetch(request).catch(() => caches.match(OFFLINE)));
        return;
    }

    // Aset build dan ikon: cache-first dengan pembaruan di latar.
    if (url.pathname.startsWith("/build/") || url.pathname.startsWith("/icons/")) {
        event.respondWith(
            caches.match(request).then((hit) => {
                if (hit) return hit;

                return fetch(request).then((response) => {
                    const copy = response.clone();
                    caches.open(CACHE).then((cache) => cache.put(request, copy));
                    return response;
                });
            }),
        );
    }
});
