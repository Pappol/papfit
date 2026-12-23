/** Which data the server answers with: the user's own, or the example. Unknown until the first answer. */
type Source = 'own' | 'example';

const HEADER = 'papfit-data';

let current = $state<Source>();

export const source = {
	get isExample() {
		return current === 'example';
	},

	/** Sent with every request, so that the server refuses a change meant for the other data. */
	get headers(): Record<string, string> {
		return current ? { [HEADER]: current } : {};
	},

	/** Returns whether the data was switched since the last answer, for example on another device. */
	update(response: Response): boolean {
		const received = response.headers.get(HEADER) as Source | null;
		if (!received) return false;
		if (current && current !== received) return true;
		current = received;
		return false;
	}
};
