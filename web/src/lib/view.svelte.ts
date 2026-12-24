import { untrack } from 'svelte';
import { ApiError } from '#lib/api.ts';
import { onVisible } from '#lib/clock.svelte.ts';
import { Task } from '#lib/task.svelte.ts';

/**
 * Loads and changes what a page shows, and loads it again when the page comes back into view.
 * A page that can show several days or weeks says with the key which one is open.
 */
export class View<T, K = undefined> {
	readonly task = new Task();
	#get: (key: K) => Promise<T>;
	#key: () => K;
	#loaded = $state.raw<{ key: K; data: T }>();
	#saving = $state(false);
	/** Counts the requests for data, because only the answer to the last one matters. */
	#asked = 0;
	#askedKey?: K;

	constructor(get: (key: K) => Promise<T>, key: () => K = () => undefined as K) {
		this.#get = get;
		this.#key = key;
		$effect(() => {
			key();
			untrack(() => {
				this.task.clear();
				this.load();
			});
		});
		onVisible(() => {
			// A change on its way loads by itself afterwards, and so does another key.
			if (!this.#saving && this.#askedKey === this.key) this.task.refresh(this.#refresh);
		});
	}

	get key(): K {
		return this.#key();
	}

	/** Missing while the open key loads. */
	get data(): T | undefined {
		const loaded = this.#loaded;
		return loaded && loaded.key === this.key ? loaded.data : undefined;
	}

	/** Like the data, but the one of the last key stays until the open one is there or has failed. */
	get shown(): T | undefined {
		return this.data ?? (this.task.error ? undefined : this.#loaded?.data);
	}

	/** Whether a change is being saved. */
	get busy() {
		return this.#saving;
	}

	#refresh = async () => {
		const asked = ++this.#asked;
		const key = (this.#askedKey = this.key);
		try {
			const data = await this.#get(key);
			if (asked === this.#asked) this.#loaded = { key, data };
		} catch (problem) {
			if (asked === this.#asked) throw problem;
		}
	};

	load = () => this.task.run(this.#refresh);

	/** Saves a change to what is on screen. A second tap has to wait for the first. */
	save = (change: (key: K) => Promise<void>) => {
		if (this.#saving) return;
		const { key } = this;
		let answered = false;
		this.task.run(async () => {
			this.#saving = true;
			try {
				// Trying again must not repeat a change that was saved or refused, and only loads.
				if (!answered) await change(key);
				answered = true;
				await this.#refresh();
			} catch (problem) {
				answered ||= problem instanceof ApiError && problem.isRefusal;
				throw problem;
			} finally {
				this.#saving = false;
			}
		});
	};
}
