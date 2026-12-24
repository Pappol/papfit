import { errorMessage } from '#lib/api.ts';

export type Action = () => Promise<void>;

type Failure = { action: Action; message: string; order: number };

/** Runs the requests of a page, and remembers those that failed so that they can be tried again. */
export class Task {
	#running = $state(0);
	/** The last failure of each key. */
	#failed = $state.raw<ReadonlyMap<string, Failure>>(new Map());
	#started = 0;

	get busy() {
		return this.#running > 0;
	}

	get error() {
		return [...this.#failed.values()].at(-1)?.message ?? '';
	}

	/** Actions with different keys are separate, so that one that works does not hide another's failure. */
	async run(action: Action, key = '') {
		const order = ++this.#started;
		this.#running++;
		try {
			await action();
			// A slow answer says nothing about what failed after it was asked for.
			if ((this.#failed.get(key)?.order ?? order) < order) this.#set(key);
		} catch (problem) {
			// What was asked for later still has to be tried again, so a slow failure must not hide it.
			if ((this.#failed.get(key)?.order ?? 0) < order) {
				this.#set(key, { action, message: errorMessage(problem), order });
			}
		} finally {
			this.#running--;
		}
	}

	#set(key: string, failure?: Failure) {
		const failed = new Map(this.#failed);
		failed.delete(key);
		if (failure) failed.set(key, failure);
		this.#failed = failed;
	}

	/** Loads again in the background, without hiding that something else still has to be saved. */
	async refresh(load: Action) {
		if ([...this.#failed.values()].every(({ action }) => action === load)) await this.run(load);
	}

	retry = () => {
		for (const [key, { action }] of this.#failed) this.run(action, key);
	};

	/** Forgets what failed, or only what failed with this key. */
	clear(key?: string) {
		if (key === undefined) this.#failed = new Map();
		else if (this.#failed.has(key)) this.#set(key);
	}
}
