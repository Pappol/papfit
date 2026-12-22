// Shows notifications in browsers that need a service worker to do it. Safari on iOS 18.4 and later
// shows the same message by itself.

self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (event) => event.waitUntil(self.clients.claim()));

self.addEventListener('push', (event) => {
	const { title, body, lang, navigate } = event.data.json().notification;
	event.waitUntil(
		self.registration.showNotification(title, {
			body,
			lang,
			icon: '/icon-192.png',
			data: { navigate }
		})
	);
});

self.addEventListener('notificationclick', (event) => {
	event.notification.close();
	event.waitUntil(open(event.notification.data.navigate));
});

async function open(url) {
	const [client] = await self.clients.matchAll({ type: 'window' });
	if (!client) return self.clients.openWindow(url);
	await client.focus();
	return client.navigate(url);
}
