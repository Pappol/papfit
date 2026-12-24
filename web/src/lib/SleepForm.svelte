<script lang="ts">
	import { saveNight, type Rest } from '#lib/api.ts';
	import { Form } from '#lib/form.svelte.ts';
	import { parseDuration, SLEEP_QUALITIES } from '#lib/format.ts';

	let { day, night, onsaved }: { day: string; night?: Rest; onsaved: () => Promise<void> } =
		$props();

	const id = $props.id();

	// The form starts from the saved night, and then belongs to the user.
	// svelte-ignore state_referenced_locally
	let hours = $state(night ? String(Math.floor(night.minutes / 60)) : '');
	// svelte-ignore state_referenced_locally
	let minutes = $state(night ? String(night.minutes % 60) : '');
	// svelte-ignore state_referenced_locally
	let quality = $state(night?.quality);

	const form = new Form(() => {
		const total = parseDuration(hours, minutes);
		if (total === null) return 'Inserisci ore e minuti come numeri, per esempio 7 e 30.';
		if (quality === undefined) return "Scegli anche com'è stato il sonno.";
		const night = { minutes: total, quality };
		return async () => {
			await saveNight(day, night);
			await onsaved();
		};
	});
</script>

<form onsubmit={form.submit}>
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
	<button class="primary" disabled={form.saving}>Salva</button>
	{#if form.error}<p class="danger" role="alert">{form.error}</p>{/if}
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
	}

	p {
		margin: 0;
	}
</style>
