/** The point of a chart that the user reads, with a finger, a mouse or the arrow keys. */
export class Selection {
	index = $state<number>();
	#positions: () => number[];

	/** Takes how far each point is from the left edge of the chart. */
	constructor(positions: () => number[]) {
		this.#positions = positions;
	}

	point = (event: PointerEvent & { currentTarget: Element }) => {
		const pointer = event.clientX - event.currentTarget.getBoundingClientRect().left;
		const distances = this.#positions().map((position) => Math.abs(position - pointer));
		if (distances.length) this.index = distances.indexOf(Math.min(...distances));
	};

	move = (event: KeyboardEvent) => {
		const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
		if (step === undefined) return;
		event.preventDefault();
		const last = this.#positions().length - 1;
		if (last >= 0) this.index = Math.max(0, Math.min(last, (this.index ?? last) + step));
	};

	clear = () => {
		this.index = undefined;
	};
}
