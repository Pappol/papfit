<script lang="ts">
	import type { TrainingDay } from '#lib/api.ts';
	import { today, WEEKDAYS } from '#lib/format.ts';

	let { week }: { week: TrainingDay[] } = $props();

	const KINDS = [
		['done', 'Dal piano'],
		['other', 'Altre attività'],
		['planned', 'Ancora da fare']
	] as const;

	const bars = $derived(
		week.map(({ day, planned, sessions }) => ({
			day,
			done: planned?.done_minutes ?? 0,
			other: sessions.reduce((sum, session) => sum + session.minutes, 0),
			planned: planned && !planned.status ? planned.minutes : 0
		}))
	);
	const scale = $derived(Math.max(30, ...bars.map((bar) => bar.done + bar.other + bar.planned)));
	const totals = $derived(
		KINDS.map(([kind, name]) => ({
			kind,
			name,
			minutes: bars.reduce((sum, bar) => sum + bar[kind], 0)
		})).filter(({ minutes }) => minutes > 0)
	);
	const description = $derived(
		bars
			.map((bar, i) => {
				const parts = KINDS.filter(([kind]) => bar[kind] > 0).map(
					([kind, name]) => `${name.toLowerCase()} ${bar[kind]} minuti`
				);
				return `${WEEKDAYS[i]}: ${parts.join(', ') || 'niente'}`;
			})
			.join('. ')
	);
</script>

<div class="week" role="img" aria-label={description}>
	{#each bars as bar, i (bar.day)}
		<div class={['day', { today: bar.day === today() }]}>
			<div class="track">
				{#each KINDS as [kind] (kind)}
					{#if bar[kind]}<span class={kind} style:height="{(bar[kind] / scale) * 100}%"></span>{/if}
				{/each}
			</div>
			{WEEKDAYS[i]?.slice(0, 3)}
		</div>
	{/each}
</div>
<ul>
	{#each totals as { kind, name, minutes } (kind)}
		<li><i class={kind}></i>{name} <b>{minutes} min</b></li>
	{/each}
</ul>

<style>
	.week {
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		gap: 0.5rem;
		margin-top: 1.75rem;
	}

	.day {
		color: var(--text-muted);
		font-size: 0.8125rem;
		text-align: center;
	}

	.today {
		color: var(--text);
		font-weight: 600;
	}

	/* The first part stands on the line at the bottom. */
	.track {
		display: flex;
		flex-direction: column-reverse;
		gap: 2px;
		height: 7rem;
		margin-bottom: 0.5rem;
		border-bottom: 1px solid var(--control);
	}

	span {
		flex: 0 1 auto;
		border-radius: 4px 4px 0 0;
		transition: height 200ms;
	}

	.done {
		background: var(--orange);
	}

	.other {
		background: var(--secondary);
	}

	.planned {
		background: var(--subtle);
		box-shadow: inset 0 0 0 1px var(--control);
	}

	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem 1.25rem;
		margin: 1rem 0 0;
		padding: 0;
		color: var(--text-muted);
		font-size: 0.875rem;
		list-style: none;
	}

	li {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	i {
		width: 0.75rem;
		height: 0.75rem;
		border-radius: 2px;
	}

	b {
		color: var(--text);
		font-weight: 500;
	}
</style>
