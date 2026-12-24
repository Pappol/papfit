<script lang="ts">
	import { goto } from '$app/navigation';
	import { getSleep } from '#lib/api.ts';
	import { dayPath, dayView } from '#lib/day.svelte.ts';
	import DayHeader from '#lib/DayHeader.svelte';
	import Problem from '#lib/Problem.svelte';
	import SleepForm from '#lib/SleepForm.svelte';

	const view = dayView(async (day) => ({
		night: (await getSleep()).nights.find((night) => night.day === day)
	}));
	const { task } = view;
	const day = $derived(view.key);
</script>

<div class="narrow">
	<DayHeader {day} title="Sonno" />

	<Problem {task} />

	{#if view.data}
		{const data = $derived(view.data)}
		<SleepForm {day} night={data.night} onsaved={() => goto(dayPath('/', day))} />
	{:else if !task.error}
		<p class="muted">Caricamento…</p>
	{/if}
</div>
