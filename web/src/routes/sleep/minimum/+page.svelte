<script lang="ts">
	import { goto } from '$app/navigation';
	import { errorMessage, getSleep, saveSleepMinimum } from '#lib/api.ts';
	import BackLink from '#lib/BackLink.svelte';
	import { parseDuration } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';

	const task = new Task();
	let loaded = $state(false);
	let hours = $state('');
	let minutes = $state('');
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
		saving = true;
		try {
			await saveSleepMinimum(total);
			await goto('/sleep');
		} catch (problem) {
			error = errorMessage(problem);
		} finally {
			saving = false;
		}
	}

	task.run(async () => {
		const { min_minutes } = await getSleep();
		hours = String(Math.floor(min_minutes / 60));
		minutes = String(min_minutes % 60);
		loaded = true;
	});
</script>

<svelte:head><title>Minimo a notte · Papfit</title></svelte:head>

<BackLink href="/sleep" name="Sonno" />
<h1>Minimo a notte</h1>

<Problem {task} />

{#if loaded}
	<form onsubmit={submit}>
		<label>
			Ore
			<input type="text" inputmode="numeric" autocomplete="off" required bind:value={hours} />
		</label>
		<label>
			Minuti
			<input type="text" inputmode="numeric" autocomplete="off" bind:value={minutes} />
		</label>
		<button class="primary" disabled={saving}>Salva minimo</button>
	</form>
	{#if error}<p class="danger" role="alert">{error}</p>{/if}
	<p class="prose">Per gli adulti si consigliano almeno 7 ore.</p>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	form {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 1rem 0.75rem;
		max-width: 28rem;
		margin-bottom: 1.25rem;
	}

	button {
		justify-self: start;
	}
</style>
