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
	/** Whether the field for another duration is open. */
	let correcting = $state(false);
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
		correcting = false;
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
		{#if onlog && correcting}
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
		<div class="actions">
			{#if onlog && workout.status !== 'skipped'}
				<button class="quiet" aria-expanded={correcting} onclick={() => (correcting = !correcting)}>
					{correcting ? 'Annulla' : 'Durata diversa'}
				</button>
			{/if}
			{@render skip()}
		</div>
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
		margin-top: 1rem;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		column-gap: 1.25rem;
		margin-top: 0.5rem;
	}

	.quiet {
		font-size: 0.875rem;
	}

	label {
		width: 9rem;
	}

	p {
		margin: 0;
	}
</style>
