import { on } from 'svelte/events';
import { today } from '#lib/format.ts';

let day = $state(today());

// iOS keeps a Home Screen app in memory, so a page can come back into view on another day.
on(document, 'visibilitychange', () => {
	if (document.visibilityState === 'visible') clock.update();
});

/** The day for what is on screen. Requests use today() instead, which is also right past midnight. */
export const clock = {
	get today() {
		return day;
	},

	/** Not at midnight itself, because that would take away a page while the user types in it. */
	update() {
		day = today();
	}
};

/** Runs when the page comes back into view, after the clock is set. */
export function onVisible(action: () => void) {
	$effect(() =>
		on(document, 'visibilitychange', () => {
			if (document.visibilityState === 'visible') action();
		})
	);
}
