<script lang="ts">
	import { getPatterns, type Pattern, type Patterns } from '#lib/api.ts';
	import { formatDuration, formatKcal, formatNumber, today } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import Problem from '#lib/Problem.svelte';
	import { Task } from '#lib/task.svelte.ts';

	type Wording = {
		name: string;
		more: string;
		less: string;
		/** What the averages measure. */
		measure: string;
		with: string;
		without: string;
		format: (average: number) => string;
		/** The end of the scale, for values that have one. */
		max?: number;
	};

	let loaded = $state.raw<Patterns>();
	const task = new Task();

	const shortNight = $derived(`Notte sotto ${formatDuration(loaded?.min_sleep_minutes ?? 0)}`);
	const wordings: Record<Pattern['question'], Wording> = $derived({
		short_night_extras: {
			name: 'Notti corte ed extra',
			more: 'Dopo una notte corta gli extra aumentano',
			less: 'Dopo una notte corta gli extra diminuiscono',
			measure: 'Extra al giorno, in media',
			with: shortNight,
			without: 'Altre notti',
			format: formatKcal
		},
		short_night_workouts: {
			name: 'Notti corte e attività',
			more: "Dopo una notte corta completi più spesso l'attività",
			less: "Dopo una notte corta salti più spesso l'attività",
			measure: 'Attività del piano completate',
			with: shortNight,
			without: 'Altre notti',
			format: (share) => `${Math.round(share * 100)}%`,
			max: 1
		},
		active_day_sleep: {
			name: 'Attività e sonno',
			more: "Dopo un giorno con un'attività dormi di più",
			less: "Dopo un giorno con un'attività dormi di meno",
			measure: 'Sonno della notte dopo, in media',
			with: 'Con attività',
			without: 'Senza attività',
			format: formatDuration
		},
		extras_day_quality: {
			name: 'Extra e qualità del sonno',
			more: 'Dopo un giorno con extra dormi meglio',
			less: 'Dopo un giorno con extra dormi peggio',
			measure: 'Soddisfazione della notte dopo, in media',
			with: 'Con extra',
			without: 'Senza extra',
			format: (quality) => `${formatNumber(quality)} su 5`,
			max: 5
		},
		weekend_extras: {
			name: 'Fine settimana ed extra',
			more: 'Nel fine settimana gli extra aumentano',
			less: 'Nel fine settimana gli extra diminuiscono',
			measure: 'Extra al giorno, in media',
			with: 'Sabato e domenica',
			without: 'Altri giorni',
			format: formatKcal
		}
	});

	const answered = (answer: Pattern['answer']) =>
		loaded?.patterns.filter((pattern) => pattern.answer === answer) ?? [];
	const different = $derived(answered('different'));
	const unclear = $derived(answered('unclear'));
	const tooFew = $derived(answered('too_few_days'));

	const refresh = async () => {
		loaded = await getPatterns(today());
	};

	// iOS keeps a Home Screen app in memory, so refresh when it comes back into view.
	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') task.refresh(refresh);
	}

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Abitudini · Papfit</title></svelte:head>

<Problem {task} />

{#snippet bar(kind: 'with' | 'without', pattern: Pattern, wording: Wording)}
	{const average = $derived(pattern[kind].average ?? 0)}
	{const max = $derived(
		wording.max ?? Math.max(pattern.with.average ?? 0, pattern.without.average ?? 0)
	)}
	<div class="group">
		<dt>{wording[kind]} <small>({pattern[kind].days} giorni)</small></dt>
		<dd>{wording.format(average)}</dd>
		<span class={['bar', kind]} style:width="{max ? (average / max) * 100 : 0}%"></span>
	</div>
{/snippet}

<h1 class="unseen">Abitudini</h1>

{#if loaded}
	{const minDays = $derived(loaded.min_days)}
	{#if !different.length}
		<p class="prose">
			Per ora nessuna differenza chiara tra i tuoi giorni. Più ne segni, più è facile trovarne.
		</p>
	{/if}
	{#each different as pattern (pattern.question)}
		{const wording = $derived(wordings[pattern.question])}
		{const isMore = $derived((pattern.with.average ?? 0) > (pattern.without.average ?? 0))}
		<section>
			<h2>{isMore ? wording.more : wording.less}</h2>
			<p class="muted">{wording.measure}</p>
			<dl>
				{@render bar('with', pattern, wording)}
				{@render bar('without', pattern, wording)}
			</dl>
		</section>
	{/each}

	{#if unclear.length || tooFew.length}
		<section>
			<details>
				<summary>
					Altri confronti: {unclear.length + tooFew.length}
					<Icon name="down" size={16} />
				</summary>
				<ul>
					{#each unclear as { question } (question)}
						<li>{wordings[question].name}<small>Nessuna differenza chiara</small></li>
					{/each}
					{#each tooFew as pattern (pattern.question)}
						{const wording = $derived(wordings[pattern.question])}
						<li>
							{wording.name}
							<small>
								Servono altri giorni.
								{#each ['with', 'without'] as const as kind (kind)}
									<span>
										{wording[kind]}: {Math.min(pattern[kind].days, minDays)} di {minDays}
									</span>
								{/each}
							</small>
						</li>
					{/each}
				</ul>
			</details>
		</section>
	{/if}

	<section>
		<details>
			<summary>Come funziona <Icon name="down" size={16} /></summary>
			<p class="prose">
				Papfit confronta i tuoi giorni delle ultime 12 settimane e mostra solo le differenze che
				difficilmente sono un caso. Per gli extra contano solo i giorni con tutti i pasti segnati,
				anche come saltati.
			</p>
			<p class="prose">
				Due cose che vanno insieme non sono per forza una la causa dell'altra. Per esempio, una
				serata fuori può portare sia extra sia poco sonno.
			</p>
		</details>
	</section>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	h2 {
		margin-bottom: 0.25rem;
	}

	dl {
		margin: 1rem 0 0;
	}

	.group {
		display: grid;
		grid-template-columns: 1fr auto;
		gap: 0.375rem 1rem;
	}

	.group + .group {
		margin-top: 1rem;
	}

	dd {
		margin: 0;
		font-weight: 500;
	}

	small {
		color: var(--text-muted);
		font-size: 0.875rem;
	}

	/* An average of zero still shows where the bar starts. */
	.bar {
		grid-column: 1 / -1;
		box-sizing: border-box;
		min-width: 2px;
		height: 0.75rem;
		border-radius: 0 4px 4px 0;
	}

	.with {
		background: var(--secondary);
	}

	.without {
		background: var(--subtle);
		box-shadow: inset 0 0 0 1px var(--control);
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		padding-block: 0.5rem;
	}

	li small {
		display: flex;
		flex-wrap: wrap;
		gap: 0 1.25rem;
	}
</style>
