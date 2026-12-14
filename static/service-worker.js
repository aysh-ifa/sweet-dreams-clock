
const CACHE_NAME = "sweet-dreams-clock-v1";

const APP_FILES = [
    "/",
    "/static/style.css",
    "/static/manifest.json"
];

// Install service worker and cache essential files
self.addEventListener("install", (event) => {
    event.waitUntil(
        caches.open(CACHE_NAME).then((cache) => {
            return cache.addAll(APP_FILES);
        })
    );

    self.skipWaiting();
});

// Remove old caches
self.addEventListener("activate", (event) => {
    event.waitUntil(
        caches.keys().then((cacheNames) => {
            return Promise.all(
                cacheNames
                    .filter((name) => name !== CACHE_NAME)
                    .map((name) => caches.delete(name))
            );
        })
    );

    self.clients.claim();
});

// Handle website requests
self.addEventListener("fetch", (event) => {
    const request = event.request;

    if (request.method !== "GET") return;

    const url = new URL(request.url);

    if (url.origin !== self.location.origin) return;

    // Always fetch live clock data from the server
    if (url.pathname === "/clock") return;

    // Network first for the main page
    if (request.mode === "navigate") {
        event.respondWith(
            fetch(request).then((response) => {
                if (response.ok) {
                    const copy = response.clone();
                    caches.open(CACHE_NAME).then((cache) => {
                        cache.put("/", copy);
                    });
                }
                return response;
            }).catch(async () => {
                return await caches.match("/") ||
                    Response.error();
            })
        );
        return;
    }

    // Cache first for static resources
    event.respondWith(
        caches.match(request).then((cached) => {
            return cached || fetch(request);
        })
    );
});
