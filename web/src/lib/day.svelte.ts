import { untrack } from 'svelte';
import { goto } from '$app/navigation';
import { page } from '$app/state';
import { clock } from '#lib/clock.svelte.ts';
import { dayNumber, today } from '#lib/format.ts';
import { View } from '#lib/view.svelte.ts';

/** The address of a page about one day. Without a day, it always means today. */
export const dayPath = (path: string, day: string) =>
	day === today() ? path : `${path}?day=${day}`;

export const isDay = (text: string) =>
	/^\d{4}-\d{2}-\d{2}$/.test(text) && !Number.isNaN(dayNumber(text));

/** What a page shows about the day in its address. The future has nothing to log yet. */
export function dayView<T>(get: (day: string) => Promise<T>): View<T, string> {
	const asked = $derived(page.url.searchParams.get('day') ?? '');
	const day = $derived(isDay(asked) && asked < clock.today ? asked : clock.today);

	// Reminders name the day they were sent on. While that is today, the page has to follow today, or it
	// would still log on that day when the app comes back the next morning.
	$effect(() => {
		if (asked && asked === untrack(() => clock.today)) {
			goto(page.url.pathname, { replace: true, reset: false });
		}
	});

	return new View(get, () => day);
}
