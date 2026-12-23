<script lang="ts">
	import { errorMessage, saveReminder, type Reminder, type Schedule } from '#lib/api.ts';
	import Icon from '#lib/Icon.svelte';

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

	const id = $props.id();
	const DAYS = ['Lun', 'Mar', 'Mer', 'Gio', 'Ven', 'Sab', 'Dom'];

	// The form starts from the saved schedule, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	const { kind, ...initial } = reminder;
	let stored = $state.raw<Schedule>(initial);
	let open = $state(false);
	let enabled = $state(initial.enabled);
	let time = $state(initial.time);
	let weekdays = $state(initial.weekdays);
	let saving = $state(false);
	let saved = $state(false);
	let error = $state('');

	/** What is saved, not what is being typed. */
	const summary = $derived.by(() => {
		const { weekdays, time } = stored;
		const days = [...weekdays].sort().map((day) => DAYS[day - 1]);
		return `${days.length === 7 ? 'Ogni giorno' : days.join(', ')}, ${time}`;
	});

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
	<div class="head">
		<h2>
			<button
				type="button"
				aria-expanded={open && enabled}
				aria-controls={id}
				disabled={!enabled}
				onclick={() => (open = !open)}
			>
				{texts.title}
				<span class="about">
					{enabled ? summary : 'Disattivato'}
					{#if enabled}<Icon name="down" size={14} />{/if}
				</span>
			</button>
		</h2>
		<input
			type="checkbox"
			role="switch"
			aria-label={texts.label}
			disabled={saving}
			bind:checked={enabled}
			onchange={toggle}
		/>
	</div>
	<div class="details" {id} hidden={!open || !enabled}>
		<p class="prose">{texts.note}</p>
		<fieldset>
			<legend>Giorni</legend>
			{#each DAYS as day, i (day)}
				<label class="tile">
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
	</div>
	{#if error}<p class="danger" role="alert">{error}</p>{/if}
</form>

<style>
	.details:not([hidden]) {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 1rem;
		padding-block: 0.5rem 1.25rem;
	}

	p,
	h2 {
		margin: 0;
	}

	.head {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	h2 {
		flex: 1;
	}

	h2 button {
		width: 100%;
		padding: 0.875rem 0;
		font-size: 1.0625rem;
		letter-spacing: 0;
		opacity: 1;
		text-align: left;
	}

	.about {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		margin-top: 0.125rem;
		color: var(--text-muted);
		font-size: 0.875rem;
		font-weight: 400;
	}

	.about :global(svg) {
		transition: transform 150ms;
	}

	[aria-expanded='true'] .about :global(svg) {
		transform: rotate(180deg);
	}

	/* The clear border around the switch makes the area to tap as high as other controls. */
	.head input {
		flex: none;
		width: 3.25rem;
		height: 2.75rem;
		margin: 0;
		padding: 0.1875rem;
		border: solid transparent;
		border-width: 0.375rem 0;
		border-radius: 1rem / 1.375rem;
		background: var(--control) padding-box;
		cursor: pointer;
	}

	.head input::before {
		display: block;
		width: 1.625rem;
		height: 1.625rem;
		border-radius: 50%;
		background: var(--background);
		content: '';
		transition: translate 150ms;
	}

	.head input:checked {
		background: var(--secondary) padding-box;
	}

	.head input:checked::before {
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
