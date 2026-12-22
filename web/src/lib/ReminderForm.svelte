<script lang="ts">
	import { errorMessage, saveReminder, type Reminder } from '#lib/api.ts';

	let { reminder }: { reminder: Reminder } = $props();

	const TEXTS = {
		log_meals: {
			label: 'Remind me to log my meals',
			skipped: 'Skipped if every planned meal is already ticked off or skipped.'
		},
		weigh_in: {
			label: 'Remind me to weigh in',
			skipped: 'Skipped if you already entered your weight that day.'
		}
	};
	const texts = $derived(TEXTS[reminder.kind]);

	const DAYS = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

	// The form starts from the saved schedule, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	let schedule = $state({
		enabled: reminder.enabled,
		time: reminder.time,
		weekdays: reminder.weekdays
	});
	let saving = $state(false);
	let saved = $state(false);
	let error = $state('');

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		saving = true;
		saved = false;
		error = '';
		try {
			await saveReminder(reminder.kind, schedule);
			saved = true;
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			saving = false;
		}
	}
</script>

<form onsubmit={submit} oninput={() => (saved = false)}>
	<label class="check">
		<input type="checkbox" bind:checked={schedule.enabled} />
		{texts.label}
	</label>
	{#if schedule.enabled}
		<fieldset>
			<legend>Days</legend>
			{#each DAYS as day, i (day)}
				<label class="day">
					<input type="checkbox" value={i + 1} bind:group={schedule.weekdays} />
					{day}
				</label>
			{/each}
		</fieldset>
		<label>
			Time
			<input type="time" required bind:value={schedule.time} />
		</label>
		<p class="muted">{texts.skipped}</p>
	{/if}
	<button class="primary" disabled={saving}>Save</button>
	{#if error}
		<p class="danger" role="alert">{error}</p>
	{:else if saved}
		<p class="muted" role="status">Saved.</p>
	{/if}
</form>

<style>
	form {
		display: grid;
		gap: 0.75rem;
	}

	p {
		margin: 0;
	}

	.check {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-height: 2.75rem;
		color: var(--text);
		font-size: 1rem;
	}

	.check input {
		width: 1.5rem;
		height: 1.5rem;
		margin: 0;
		accent-color: var(--accent);
		appearance: auto;
	}

	fieldset {
		display: grid;
		grid-template-columns: repeat(7, 1fr);
		gap: 0.25rem;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		margin-bottom: 0.25rem;
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	.day {
		position: relative;
		display: grid;
		place-items: center;
		min-height: 2.75rem;
		border: 1px solid var(--border);
		border-radius: 0.5rem;
	}

	.day:has(:checked) {
		border-color: var(--accent);
		background: var(--accent);
		color: var(--surface);
		font-weight: 600;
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
	}
</style>
