import { deleteDevice, getNotifications, saveDevice } from '#lib/api.ts';

/** Remembers that the user wants notifications here, to notice when the browser drops them. */
const WANTED = 'notifications-wanted';

type Support = 'supported' | 'needs-home-screen' | 'unsupported';

export function support(): Support {
	if ('serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window) {
		return 'supported';
	}
	// iOS only offers notifications to apps opened from the Home Screen. An iPad says it is a Mac.
	const { userAgent, maxTouchPoints } = navigator;
	const isIos =
		/iPhone|iPad/.test(userAgent) || (/Macintosh/.test(userAgent) && maxTouchPoints > 1);
	return isIos ? 'needs-home-screen' : 'unsupported';
}

export async function currentSubscription(): Promise<PushSubscription | null> {
	if (support() !== 'supported') return null;
	const registration = await navigator.serviceWorker.getRegistration();
	return (await registration?.pushManager.getSubscription()) ?? null;
}

async function register(subscription: PushSubscription) {
	const { endpoint, keys } = subscription.toJSON();
	await saveDevice({
		endpoint: endpoint!,
		p256dh: keys!.p256dh!,
		auth: keys!.auth!,
		app_url: location.origin,
		timezone: Intl.DateTimeFormat().resolvedOptions().timeZone
	});
}

/** Returns null if the user did not allow notifications. Must be called from a tap. */
export async function turnOn(): Promise<PushSubscription | null> {
	// iOS only shows its question right after a tap, so ask before anything else.
	if ((await Notification.requestPermission()) !== 'granted') return null;

	const { public_key } = await getNotifications();
	await navigator.serviceWorker.register('/sw.js');
	const { pushManager } = await navigator.serviceWorker.ready;
	// An old subscription may belong to another server key.
	await (await pushManager.getSubscription())?.unsubscribe();
	const subscription = await pushManager.subscribe({
		userVisibleOnly: true,
		applicationServerKey: public_key
	});
	await register(subscription);
	localStorage.setItem(WANTED, 'yes');
	return subscription;
}

export async function turnOff(subscription: PushSubscription) {
	await deleteDevice(subscription.endpoint);
	await subscription.unsubscribe();
	localStorage.removeItem(WANTED);
}

/**
 * Tells the server about this device again, in case it was forgotten or its time zone changed.
 * Returns whether the browser dropped notifications that the user wanted.
 */
export async function refreshDevice(): Promise<boolean> {
	const subscription = await currentSubscription();
	if (subscription) await register(subscription);
	return !subscription && localStorage.getItem(WANTED) !== null;
}
