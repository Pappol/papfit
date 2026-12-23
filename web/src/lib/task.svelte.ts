import { errorMessage } from '#lib/api.ts';

type Action = () => Promise<void>;

/** Runs the requests of a page, and remembers the one that failed so that it can be tried again. */
export class Task {
	#running = $state(0);
	#failed = $state.raw<{ action: Action; message: string }>();

	get busy() {
		return this.#running > 0;
	}

	get error() {
		return this.#failed?.message ?? '';
	}

	async run(action: Action) {
		this.#running++;
		try {
			await action();
			this.#failed = undefined;
		} catch (problem) {
			this.#failed = { action, message: errorMessage(problem) };
		} finally {
			this.#running--;
		}
	}

	/** Loads again in the background, without hiding that something else still has to be saved. */
	async refresh(load: Action) {
		if (!this.#failed || this.#failed.action === load) await this.run(load);
	}

	retry = () => this.#failed && this.run(this.#failed.action);

	clear() {
		this.#failed = undefined;
	}
}
