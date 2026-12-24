import { errorMessage } from '#lib/api.ts';
import type { Action } from '#lib/task.svelte.ts';

/** Sends what the user typed. `read` returns how to save it, or what is wrong with it. */
export class Form {
	saving = $state(false);
	error = $state('');
	#read: () => Action | string;

	constructor(read: () => Action | string) {
		this.#read = read;
	}

	submit = async (event: SubmitEvent) => {
		event.preventDefault();
		const save = this.#read();
		this.error = typeof save === 'string' ? save : '';
		if (typeof save === 'string') return;
		this.saving = true;
		try {
			await save();
		} catch (problem) {
			this.error = errorMessage(problem);
		} finally {
			this.saving = false;
		}
	};
}
