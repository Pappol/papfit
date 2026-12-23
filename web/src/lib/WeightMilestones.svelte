<script lang="ts">
	import type { Milestone } from '#lib/api.ts';
	import { formatDate, formatKg, formatNumber } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';

	/** The last milestone is the goal or, without a goal, the next one. */
	let { milestones, trendKg }: { milestones: Milestone[]; trendKg: number } = $props();

	const end = $derived(milestones.at(-1)!);
	const startKg = $derived(end.kg + end.lost_kg);
	const next = $derived(milestones.find((m) => !m.reached_on));
	const reached = $derived(milestones.filter((m) => m.reached_on).toReversed());

	const percent = (lostKg: number) => Math.min(100, Math.max(0, (lostKg / end.lost_kg) * 100));
	const lost = (m: Milestone) =>
		`${formatNumber(m.lost_kg)} kg persi${m.is_goal ? ', il tuo obiettivo' : ''}`;
</script>

<!-- The text below says the same in words. -->
<div class="track" aria-hidden="true">
	<div class="line"></div>
	<div class="line done" style:width="{percent(startKg - trendKg)}%"></div>
	{#each milestones as m (m.kg)}
		<span
			class={['mark', { reached: m.reached_on, next: m === next, goal: m.is_goal }]}
			style:left="{percent(m.lost_kg)}%"
		>
			{#if m.reached_on}<Icon name="check" size={14} />{/if}
		</span>
	{/each}
</div>
<div class="ends">
	<span>Inizio {formatKg(startKg)} kg</span>
	<span>{end.is_goal ? 'Obiettivo' : 'Prossimo'} {formatKg(end.kg)} kg</span>
</div>

<div class="words">
	{#if next}
		<p>
			<strong>Mancano {formatKg(Math.max(0.1, trendKg - next.kg))} kg</strong>
			<span class="muted">Prossimo traguardo: {lost(next)}, a {formatKg(next.kg)} kg</span>
		</p>
	{:else}
		<p><strong>Hai raggiunto il tuo obiettivo</strong></p>
	{/if}
	{#if reached.length > 0}
		<details>
			<summary>Traguardi raggiunti: {reached.length} <Icon name="down" size={16} /></summary>
			<ul>
				{#each reached as m (m.kg)}
					<li class="row">
						<span><Icon name="check" size={18} />{lost(m)}</span>
						<span class="muted">{formatDate(m.reached_on!)}</span>
					</li>
				{/each}
			</ul>
		</details>
	{/if}
</div>

<style>
	/* The inset keeps the outer marks inside the page. */
	.track {
		position: relative;
		height: 1.5rem;
		margin: 1.25rem 0.75rem 0.5rem 0;
	}

	.line {
		position: absolute;
		top: calc(50% - 1.5px);
		width: 100%;
		height: 3px;
		border-radius: 2px;
		background: var(--subtle);
	}

	.line.done {
		background: var(--orange);
	}

	.mark {
		position: absolute;
		top: 50%;
		display: grid;
		box-sizing: border-box;
		width: 0.5rem;
		height: 0.5rem;
		place-items: center;
		border-radius: 50%;
		background: var(--control);
		translate: -50% -50%;
	}

	.goal,
	.next {
		width: 1rem;
		height: 1rem;
		border: 2px solid var(--control);
		background: var(--background);
	}

	.next {
		border-color: var(--text);
	}

	.reached {
		width: 1.25rem;
		height: 1.25rem;
		border: 0;
		background: var(--green);
		color: var(--background);
	}

	.ends {
		display: flex;
		justify-content: space-between;
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	.words {
		display: grid;
		gap: 1rem;
		margin-top: 1.5rem;
	}

	p {
		margin: 0;
	}

	p strong {
		display: block;
		font-size: 1.125rem;
		font-weight: 500;
	}

	p span,
	li {
		font-size: 0.9375rem;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		padding-block: 0.375rem;
	}

	li span:first-child {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	li :global(svg) {
		color: var(--green);
	}

	@media (min-width: 56rem) {
		.words {
			grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
			align-items: start;
			gap: 5rem;
		}
	}
</style>
