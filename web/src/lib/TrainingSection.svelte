<script lang="ts">
	import {
		addSession,
		deleteSession,
		logWorkout,
		type Session,
		type Sport,
		type TrainingDay
	} from '#lib/api.ts';
	import { formatEffort, parseWholeNumber, SPORT_NAMES, today } from '#lib/format.ts';
	import WorkoutRow from '#lib/WorkoutRow.svelte';

	let {
		training,
		busy,
		save
	}: {
		training: TrainingDay;
		busy: boolean;
		/** Saves a change to the day on screen and loads it again. */
		save: (change: (day: string) => Promise<void>) => void;
	} = $props();

	let adding = $state(false);
	let sport = $state<Sport>('walking');
	let text = $state('');
	let error = $state('');
	/** The last deleted session, to be able to put it back. */
	let deleted = $state.raw<Session>();

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const minutes = parseWholeNumber(text);
		error = minutes === null ? 'Inserisci i minuti come numero intero, per esempio 25.' : '';
		if (minutes === null) return;
		save(async (day) => {
			await addSession(day, sport, minutes);
			adding = false;
			text = '';
		});
	}

	const remove = (session: Session) =>
		save(async () => {
			await deleteSession(session.id);
			deleted = session;
		});

	const putBack = (session: Session) =>
		save(async (day) => {
			await addSession(day, session.sport, session.minutes);
			deleted = undefined;
		});
</script>

<section>
	<h2>Attività</h2>
	{#if training.planned}
		<WorkoutRow
			workout={training.planned}
			startsOpen={training.day === today() && !training.planned.status}
			{busy}
			onlog={(status, minutes) => save((day) => logWorkout(day, status, minutes))}
		/>
	{:else if training.has_plan}
		<p class="prose">Giorno di riposo.</p>
	{:else}
		<p class="prose">Per questo giorno non c'è un piano attività.</p>
		<p><a href="/training">Vai al piano attività</a></p>
	{/if}

	{#if training.sessions.length}
		<ul>
			{#each training.sessions as session (session.id)}
				<li>
					<span>{SPORT_NAMES[session.sport]}</span>
					<span class="muted">{formatEffort(session.minutes, session.kcal)}</span>
					<button
						class="quiet"
						aria-label="Elimina {SPORT_NAMES[session.sport]}, {session.minutes} min"
						aria-disabled={busy}
						onclick={() => remove(session)}
					>
						Elimina
					</button>
				</li>
			{/each}
		</ul>
	{/if}
	<div role="status">
		{#if deleted}
			{const session = $derived(deleted)}
			<p class="deleted muted">
				Hai eliminato: {SPORT_NAMES[session.sport]}, {session.minutes} min.
				<button class="quiet" aria-disabled={busy} onclick={() => putBack(session)}>Annulla</button>
			</p>
		{/if}
	</div>

	{#if adding}
		<form onsubmit={submit}>
			<label>
				Attività
				<select bind:value={sport}>
					{#each Object.entries(SPORT_NAMES) as [value, name] (value)}
						<option {value}>{name}</option>
					{/each}
				</select>
			</label>
			<label>
				Minuti
				<input type="text" inputmode="numeric" autocomplete="off" required bind:value={text} />
			</label>
			<button class="primary" disabled={busy}>Aggiungi</button>
		</form>
		{#if error}<p class="danger" role="alert">{error}</p>{/if}
	{:else}
		<button class="quiet" onclick={() => (adding = true)}>Aggiungi un'attività</button>
	{/if}
</section>

<style>
	h2 {
		margin-bottom: 0.25rem;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	li > :first-child {
		flex: 1;
	}

	.deleted button {
		margin-left: 0.5rem;
	}

	form {
		display: grid;
		grid-template-columns: 1fr 5.5rem auto;
		align-items: end;
		gap: 0.75rem;
		margin-top: 0.75rem;
	}

	form + p {
		margin: 0.75rem 0 0;
	}
</style>
