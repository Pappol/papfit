<script lang="ts">
	import { getSleep } from '#lib/api.ts';
	import { clock } from '#lib/clock.svelte.ts';
	import { addDays, averageRest, formatDuration, formatNumber } from '#lib/format.ts';
	import LinkRow from '#lib/LinkRow.svelte';
	import Problem from '#lib/Problem.svelte';
	import SleepChart from '#lib/SleepChart.svelte';
	import { View } from '#lib/view.svelte.ts';

	const view = new View(getSleep);
	const { task } = view;
	const sleep = $derived(view.data);

	/** The last seven days. */
	const recent = $derived(sleep?.nights.filter((n) => n.day > addDays(clock.today, -7)) ?? []);
	const enough = $derived(recent.filter((n) => n.minutes >= (sleep?.min_minutes ?? 0)).length);
</script>

<svelte:head><title>Sonno · Papfit</title></svelte:head>

<Problem {task} />

<h1 class="unseen">Sonno, ultimi sette giorni</h1>

{#if sleep}
	<section>
		{#if recent.length}
			{const { minutes, quality } = $derived(averageRest(recent))}
			<p class="figure">{formatDuration(minutes)}</p>
			<p class="muted">Media degli ultimi 7 giorni</p>
			<dl class="stats">
				<div>
					<dt>Notti di almeno {formatDuration(sleep.min_minutes)}</dt>
					<dd>{enough} su {recent.length}</dd>
				</div>
				<div>
					<dt>Soddisfazione</dt>
					<dd>{formatNumber(quality)} su 5</dd>
				</div>
			</dl>
		{:else}
			<p class="prose">Segna una notte per vedere quanto e come dormi.</p>
			<a class="action" href="/day/sleep">Segna la notte</a>
		{/if}
	</section>

	{#if sleep.nights.length}
		<section>
			<SleepChart nights={sleep.nights} minMinutes={sleep.min_minutes} />
		</section>
	{/if}

	<section class="links">
		<LinkRow
			href="/sleep/minimum"
			name="Minimo a notte"
			value={formatDuration(sleep.min_minutes)}
		/>
		{#if sleep.nights.length}
			<LinkRow href="/sleep/nights" name="Tutte le notti" value={String(sleep.nights.length)} />
		{/if}
	</section>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	/* Hours and minutes are longer than other figures, and must fit on one line of a phone. */
	.figure {
		margin-bottom: 0.5rem;
		font-size: 2.75rem;
	}
</style>
