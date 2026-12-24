<script lang="ts">
	import { goto } from '$app/navigation';
	import { getSleep } from '#lib/api.ts';
	import { dayPath, DayView } from '#lib/day.svelte.ts';
	import DayHeader from '#lib/DayHeader.svelte';
	import Problem from '#lib/Problem.svelte';
	import SleepForm from '#lib/SleepForm.svelte';

	const view = new DayView(async (day) => ({
		night: (await getSleep()).nights.find((night) => night.day === day)
	}));
	const { task } = view;
</script>

<svelte:document onvisibilitychange={() => view.visited()} />

<div class="narrow">
	<DayHeader day={view.day} title="Sonno" />

	<Problem {task} />

	{#if view.loaded && view.isCurrent}
		{const { day, data } = $derived(view.loaded)}
		{#key day}
			<SleepForm {day} night={data.night} onsaved={() => goto(dayPath('/', day))} />
		{/key}
	{:else if !task.error}
		<p class="muted">Caricamento…</p>
	{/if}
</div>
