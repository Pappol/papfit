import { untrack } from 'svelte';
import { page } from '$app/state';
import { dayNumber, today } from '#lib/format.ts';
import { Task } from '#lib/task.svelte.ts';

/** The address of a page about one day. Without a day, it always means today. */
export const dayPath = (path: string, day: string) =>
	day === today() ? path : `${path}?day=${day}`;

export const isDay = (text: string) =>
	/^\d{4}-\d{2}-\d{2}$/.test(text) && !Number.isNaN(dayNumber(text));

/** Loads and changes what a page shows about the day in its address. */
export class DayView<T> {
	readonly task = new Task();
	#today = $state(today());
	#asked = $derived(page.url.searchParams.get('day') ?? '');
	/** The future has nothing to log yet. */
	readonly day = $derived(
		isDay(this.#asked) && this.#asked < this.#today ? this.#asked : this.#today
	);
	/** Stays here while another day loads. */
	loaded = $state.raw<{ day: string; data: T }>();
	readonly isCurrent = $derived(this.loaded?.day === this.day);
	#get: (day: string) => Promise<T>;

	constructor(get: (day: string) => Promise<T>) {
		this.#get = get;
		$effect(() => {
			void this.day;
			untrack(() => {
				this.task.clear();
				this.load();
			});
		});
	}

	#refresh = async () => {
		const { day } = this;
		const data = await this.#get(day);
		// A slow answer must not replace the day that was opened after it.
		if (day === this.day) this.loaded = { day, data };
	};

	load = () => this.task.run(this.#refresh);

	/** Saves a change to the day on screen. A second tap has to wait for the first. */
	save = (change: (day: string) => Promise<void>) => {
		if (this.task.busy) return;
		const { day } = this;
		let saved = false;
		this.task.run(async () => {
			// Trying again after only the refresh failed must not add the same thing twice.
			if (!saved) await change(day);
			saved = true;
			await this.#refresh();
		});
	};

	/**
	 * Call it when the page comes back into view, because iOS keeps a Home Screen app in memory.
	 * Says whether a new day has started since the last visit.
	 */
	visited(): boolean {
		if (document.visibilityState !== 'visible') return false;
		const isNewDay = this.#today !== today();
		const { day } = this;
		this.#today = today();
		// A page that follows today loads the new day by itself.
		if (day === this.day) this.task.refresh(this.#refresh);
		return isNewDay;
	}
}
