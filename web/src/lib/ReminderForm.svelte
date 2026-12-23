<script lang="ts">
	import { errorMessage, saveReminder, type Reminder, type Schedule } from '#lib/api.ts';

	let { reminder }: { reminder: Reminder } = $props();

	const TEXTS = {
		log_meals: {
			title: 'Pasti',
			label: 'Ricordami di segnare i pasti',
			note: 'Non arriva se hai già spuntato o saltato tutti i pasti del piano.'
		},
		log_sleep: {
			title: 'Sonno',
			label: 'Ricordami di segnare il sonno',
			note: 'Non arriva se hai già segnato la notte.'
		},
		weekly_report: {
			title: 'Report settimanale',
			label: 'Avvisami quando il report settimanale è pronto',
			note: 'Il riepilogo di peso, pasti, attività e sonno della settimana.'
		},
		weigh_in: {
			title: 'Pesata',
			label: 'Ricordami di pesarmi',
			note: 'Non arriva se quel giorno hai già inserito il peso.'
		}
	};
	const texts = $derived(TEXTS[reminder.kind]);

	const DAYS = ['Lun', 'Mar', 'Mer', 'Gio', 'Ven', 'Sab', 'Dom'];

	// The form starts from the saved schedule, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	const { kind, ...initial } = reminder;
	let stored: Schedule = initial;
	let enabled = $state(initial.enabled);
	let time = $state(initial.time);
	let weekdays = $state(initial.weekdays);
	let saving = $state(false);
	let saved = $state(false);
	let error = $state('');

	async function save(schedule: Schedule) {
		saving = true;
		saved = false;
		error = '';
		try {
			await saveReminder(kind, schedule);
			stored = schedule;
			return true;
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			saving = false;
		}
		return false;
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		saved = await save({ enabled, time, weekdays: [...weekdays] });
	}

	/** Works at once, like any switch on a phone, and leaves unsaved days and times alone. */
	async function toggle() {
		if (!(await save({ ...stored, enabled }))) enabled = stored.enabled;
	}
</script>

<form onsubmit={submit} oninput={() => (saved = false)}>
	<label class="switch">
		<h2>{texts.title}</h2>
		<span>{enabled ? 'Attivo' : 'Disattivato'}</span>
		<input
			type="checkbox"
			role="switch"
			aria-label={texts.label}
			disabled={saving}
			bind:checked={enabled}
			onchange={toggle}
		/>
	</label>
	{#if enabled}
		<p class="prose">{texts.note}</p>
		<fieldset>
			<legend>Giorni</legend>
			{#each DAYS as day, i (day)}
				<label class="day">
					<input type="checkbox" value={i + 1} bind:group={weekdays} />
					{day}
				</label>
			{/each}
		</fieldset>
		<div class="end">
			<label>
				Orario
				<input type="time" required bind:value={time} />
			</label>
			<button class="primary" disabled={saving}>Salva</button>
			{#if saved}<p class="muted" role="status">Salvato.</p>{/if}
		</div>
	{/if}
	{#if error}<p class="danger" role="alert">{error}</p>{/if}
</form>

<style>
	form {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 1rem;
	}

	p,
	h2 {
		margin: 0;
	}

	.switch {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-height: 2.75rem;
	}

	h2 {
		margin-right: auto;
		color: var(--text);
	}

	.switch input {
		flex: none;
		width: 3.25rem;
		height: 2rem;
		margin: 0;
		padding: 0.1875rem;
		border: 0;
		border-radius: 1rem;
		background: var(--control);
		cursor: pointer;
	}

	.switch input::before {
		display: block;
		width: 1.625rem;
		height: 1.625rem;
		border-radius: 50%;
		background: var(--background);
		content: '';
		transition: translate 150ms;
	}

	.switch input:checked {
		background: var(--secondary);
	}

	.switch input:checked::before {
		translate: 1.25rem;
	}

	fieldset {
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		gap: 0.25rem;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		margin-bottom: 0.375rem;
		padding: 0;
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	.day {
		position: relative;
		display: grid;
		place-items: center;
		min-height: 2.75rem;
		border-radius: 0.625rem;
	}

	.day:has(:checked) {
		background: var(--subtle);
		box-shadow: inset 0 0 0 1.5px var(--secondary);
		color: var(--text);
		font-weight: 500;
	}

	.day:has(:focus-visible) {
		outline: 2px solid var(--text);
		outline-offset: 2px;
	}

	/* The whole tile is the button, so the box itself covers it invisibly. */
	.day input {
		position: absolute;
		inset: 0;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}

	.end {
		display: flex;
		flex-wrap: wrap;
		align-items: end;
		gap: 0.75rem;
	}

	.end input {
		display: block;
		width: 9rem;
	}

	.end p {
		line-height: 3rem;
	}
</style>
