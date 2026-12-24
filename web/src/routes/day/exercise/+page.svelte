<script lang="ts">
	import {
		addSession,
		deleteSession,
		getTrainingDay,
		logWorkout,
		newKey,
		type Session,
		type Sport
	} from '#lib/api.ts';
	import { dayView } from '#lib/day.svelte.ts';
	import DayHeader from '#lib/DayHeader.svelte';
	import { formatEffort, parseWholeNumber, SPORT_NAMES } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import WorkoutRow from '#lib/WorkoutRow.svelte';

	const view = dayView(getTrainingDay);
	const { task, save } = view;
	const day = $derived(view.key);

	let adding = $state(false);
	let sport = $state<Sport>('walking');
	let text = $state('');
	let error = $state('');
	/** Stays the same while the same activity is sent again. What was changed is another one. */
	let key = newKey();
	const startAgain = () => (key = newKey());
	// The form stays filled when the page moves on to another day.
	$effect(() => {
		if (day) startAgain();
	});
	/** The last deleted session, to be able to put it back on its day. */
	let deleted = $state.raw<{ day: string; session: Session }>();

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const minutes = parseWholeNumber(text);
		error = minutes === null ? 'Inserisci i minuti come numero intero, per esempio 25.' : '';
		if (minutes === null) return;
		const session = { sport, minutes, key };
		save(async (day) => {
			await addSession(day, session.sport, session.minutes, session.key);
			startAgain();
			adding = false;
			text = '';
		});
	}

	const remove = (session: Session) =>
		save(async (day) => {
			await deleteSession(session.id);
			deleted = { day, session };
		});

	function putBack(session: Session) {
		const key = newKey();
		save(async (day) => {
			await addSession(day, session.sport, session.minutes, key);
			deleted = undefined;
		});
	}
</script>

<div class="narrow">
	<DayHeader {day} title="Attività" />

	<Problem {task} />

	{#if view.data}
		{const data = $derived(view.data)}
		{#if data.planned}
			<WorkoutRow
				workout={data.planned}
				startsOpen={!data.planned.status}
				busy={view.busy}
				onlog={(status, minutes) => save((day) => logWorkout(day, status, minutes))}
			/>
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
				<form onsubmit={submit} oninput={startAgain}>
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
					<button class="primary" disabled={view.busy}>Aggiungi</button>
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
								aria-disabled={view.busy}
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
						<button class="quiet" aria-disabled={view.busy} onclick={() => putBack(session)}>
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
