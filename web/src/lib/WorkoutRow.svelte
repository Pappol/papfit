<script lang="ts">
	import type { DayWorkout, WorkoutStatus } from '#lib/api.ts';
	import { formatEffort, parseWholeNumber } from '#lib/format.ts';
	import LogRow from '#lib/LogRow.svelte';

	let {
		workout,
		label,
		startsOpen = false,
		busy,
		onlog
	}: {
		workout: DayWorkout;
		/** Goes before the duration, such as the weekday. */
		label?: string;
		startsOpen?: boolean;
		busy: boolean;
		/** Missing for days that are still to come. */
		onlog?: (status: WorkoutStatus | null, minutes?: number) => void;
	} = $props();

	// svelte-ignore state_referenced_locally
	let open = $state(startsOpen);
	let text = $state('');
	let error = $state('');

	const effort = $derived(
		workout.status === 'done'
			? `${formatEffort(workout.done_minutes, workout.kcal)}, fatta`
			: workout.status === 'skipped'
				? 'saltata'
				: `${workout.minutes} min`
	);

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const minutes = parseWholeNumber(text);
		error = minutes === null ? 'Inserisci i minuti come numero intero, per esempio 25.' : '';
		if (minutes === null || busy) return;
		onlog?.('done', minutes);
		text = '';
	}
</script>

<LogRow
	name={workout.name}
	about={label ? `${label}, ${effort}` : effort}
	status={workout.status}
	{open}
	{busy}
	doneLabel="Fatta"
	skipLabel="Salta questa attività"
	ontoggle={() => (open = !open)}
	{onlog}
>
	{#snippet children(skip)}
		<ol>
			{#each workout.steps as step, i (i)}<li>{step}</li>{/each}
		</ol>
		{#if onlog && workout.status !== 'skipped'}
			<form onsubmit={submit}>
				<label>
					Minuti effettivi
					<input
						type="text"
						inputmode="numeric"
						autocomplete="off"
						required
						placeholder={String(workout.done_minutes || workout.minutes)}
						bind:value={text}
					/>
				</label>
				<button class="primary">Salva</button>
			</form>
			{#if error}<p class="danger" role="alert">{error}</p>{/if}
		{/if}
		{@render skip()}
	{/snippet}
</LogRow>

<style>
	ol {
		display: grid;
		gap: 0.375rem;
		max-width: 36rem;
		margin: 0;
		padding-left: 1.25rem;
	}

	li::marker {
		color: var(--text-muted);
	}

	form {
		display: flex;
		align-items: end;
		gap: 0.75rem;
		margin-block: 1.25rem 0.5rem;
	}

	label {
		width: 9rem;
	}

	p {
		margin: 0;
	}
</style>
