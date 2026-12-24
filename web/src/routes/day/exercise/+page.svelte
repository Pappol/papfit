<script lang="ts">
	import {
		addSession,
		deleteSession,
		getTrainingDay,
		logWorkout,
		type Session,
		type Sport
	} from '#lib/api.ts';
	import { DayView } from '#lib/day.svelte.ts';
	import DayHeader from '#lib/DayHeader.svelte';
	import { formatEffort, parseWholeNumber, SPORT_NAMES } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import WorkoutRow from '#lib/WorkoutRow.svelte';

	const view = new DayView(getTrainingDay);
	const { task, save } = view;

	let adding = $state(false);
	let sport = $state<Sport>('walking');
	let text = $state('');
	let error = $state('');
	/** The last deleted session, to be able to put it back on its day. */
	let deleted = $state.raw<{ day: string; session: Session }>();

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
		save(async (day) => {
			await deleteSession(session.id);
			deleted = { day, session };
		});

	const putBack = (session: Session) =>
		save(async (day) => {
			await addSession(day, session.sport, session.minutes);
			deleted = undefined;
		});
</script>

<svelte:document onvisibilitychange={() => view.visited()} />

<div class="narrow">
	<DayHeader day={view.day} title="Attività" />

	<Problem {task} />

	{#if view.loaded && view.isCurrent}
		{const { day, data } = $derived(view.loaded)}
		{#if data.planned}
			{#key day}
				<WorkoutRow
					workout={data.planned}
					startsOpen={!data.planned.status}
					busy={task.busy}
					onlog={(status, minutes) => save((day) => logWorkout(day, status, minutes))}
				/>
			{/key}
		{:else if data.has_plan}
			<p class="prose">Giorno di riposo.</p>
		{:else}
			<p class="prose">Per questo giorno non c'è un piano attività.</p>
			<a class="action" href="/training">Vai al piano attività</a>
		{/if}

		<section>
			<div class="row">
				<h2>Altre attività</h2>
				<button
					class="quiet"
					aria-label={adding ? undefined : "Aggiungi un'altra attività"}
					onclick={() => (adding = !adding)}
				>
					{adding ? 'Annulla' : 'Aggiungi'}
				</button>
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
					<button class="primary" disabled={task.busy}>Aggiungi</button>
				</form>
				{#if error}<p class="danger" role="alert">{error}</p>{/if}
			{/if}
			{#if data.sessions.length}
				<ul>
					{#each data.sessions as session (session.id)}
						<li>
							<span>{SPORT_NAMES[session.sport]}</span>
							<span class="muted">{formatEffort(session.minutes, session.kcal)}</span>
							<button
								class="quiet"
								aria-label="Elimina {SPORT_NAMES[session.sport]}, {session.minutes} min"
								aria-disabled={task.busy}
								onclick={() => remove(session)}
							>
								Elimina
							</button>
						</li>
					{/each}
				</ul>
			{/if}
			<div role="status">
				{#if deleted?.day === day}
					{const { session } = $derived(deleted)}
					<p class="deleted muted">
						Hai eliminato: {SPORT_NAMES[session.sport]}, {session.minutes} min.
						<button class="quiet" aria-disabled={task.busy} onclick={() => putBack(session)}>
							Annulla
						</button>
					</p>
				{/if}
			</div>
		</section>
	{:else if !task.error}
		<p class="muted">Caricamento…</p>
	{/if}
</div>

<style>
	section {
		margin-top: 1rem;
	}

	h2 {
		margin: 0;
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
		margin-block: 0.25rem 1rem;
	}
</style>
