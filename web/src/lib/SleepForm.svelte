<script lang="ts">
	import { errorMessage, saveNight, type Rest } from '#lib/api.ts';
	import { parseDuration, SLEEP_QUALITIES } from '#lib/format.ts';

	let {
		day,
		night,
		onsaved,
		oncancel
	}: {
		day: string;
		night?: Rest;
		onsaved: () => Promise<void>;
		oncancel?: () => void;
	} = $props();

	const id = $props.id();

	// The form starts from the saved night, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	let hours = $state(night ? String(Math.floor(night.minutes / 60)) : '');
	// svelte-ignore state_referenced_locally
	let minutes = $state(night ? String(night.minutes % 60) : '');
	// svelte-ignore state_referenced_locally
	let quality = $state(night?.quality);
	let saving = $state(false);
	let error = $state('');

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		error = '';
		const total = parseDuration(hours, minutes);
		if (total === null) {
			error = 'Inserisci ore e minuti come numeri, per esempio 7 e 30.';
			return;
		}
		if (quality === undefined) {
			error = "Scegli anche com'è stato il sonno.";
			return;
		}
		saving = true;
		try {
			await saveNight(day, { minutes: total, quality });
			await onsaved();
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			saving = false;
		}
	}
</script>

<form onsubmit={submit}>
	<div class="time">
		<label>
			Ore
			<input type="text" inputmode="numeric" autocomplete="off" required bind:value={hours} />
		</label>
		<label>
			Minuti
			<input
				type="text"
				inputmode="numeric"
				autocomplete="off"
				placeholder="0"
				bind:value={minutes}
			/>
		</label>
	</div>
	<fieldset>
		<legend>Com'è stato il sonno?</legend>
		{#each SLEEP_QUALITIES as name, i (name)}
			<label class="tile">
				<input type="radio" name="quality-{id}" value={i + 1} bind:group={quality} />
				{name}
			</label>
		{/each}
	</fieldset>
	<div class="buttons">
		<button class="primary" disabled={saving}>Salva</button>
		{#if oncancel}<button type="button" class="quiet" onclick={oncancel}>Annulla</button>{/if}
	</div>
	{#if error}<p class="danger" role="alert">{error}</p>{/if}
</form>

<style>
	form {
		display: grid;
		gap: 1rem;
		max-width: 28rem;
	}

	.time {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.75rem;
	}

	.time input {
		font-size: 1.25rem;
		font-weight: 500;
	}

	fieldset {
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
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

	.tile {
		position: relative;
		display: grid;
		place-items: center;
		min-height: 2.75rem;
		border-radius: 0.625rem;
	}

	.tile:has(:checked) {
		background: var(--subtle);
		box-shadow: inset 0 0 0 1.5px var(--secondary);
		color: var(--text);
		font-weight: 500;
	}

	.tile:has(:focus-visible) {
		outline: 2px solid var(--text);
		outline-offset: 2px;
	}

	/* The whole tile is the button, so the box itself covers it invisibly. */
	.tile input {
		position: absolute;
		inset: 0;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}

	.buttons {
		display: flex;
		gap: 1.5rem;
	}

	.primary {
		min-width: 6.5rem;
	}

	p {
		margin: 0;
	}
</style>
