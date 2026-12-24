<script lang="ts">
	import { goto } from '$app/navigation';
	import {
		getDay,
		getReport,
		getSleep,
		getTrainingDay,
		getTrainingWeek,
		getWeight,
		type TrainingDay
	} from '#lib/api.ts';
	import Dashboard, { type Progress } from '#lib/Dashboard.svelte';
	import { dayPath, DayView, isDay } from '#lib/day.svelte.ts';
	import DaySection from '#lib/DaySection.svelte';
	import {
		addDays,
		formatDate,
		formatDayName,
		formatLeft,
		formatRest,
		SPORT_NAMES,
		today
	} from '#lib/format.ts';
	import Meter from '#lib/Meter.svelte';
	import PeriodHeader from '#lib/PeriodHeader.svelte';
	import Problem from '#lib/Problem.svelte';

	/** Earlier days are opened to log something, so only today shows it. */
	async function getProgress(day: string): Promise<Progress | undefined> {
		if (day !== today()) return undefined;
		const [weight, report, week] = await Promise.all([
			getWeight(),
			getReport(day),
			getTrainingWeek(day)
		]);
		return { weight, report, week };
	}

	const view = new DayView(async (day) => {
		const [diet, training, sleep, progress] = await Promise.all([
			getDay(day),
			getTrainingDay(day),
			getSleep(),
			getProgress(day)
		]);
		return { diet, training, progress, night: sleep.nights.find((night) => night.day === day) };
	});
	const { task } = view;

	const day = $derived(view.day);
	const data = $derived(view.isCurrent || !task.error ? view.loaded?.data : undefined);

	const show = (day: string) => goto(dayPath('/', day), { replace: true, reset: false });

	function pick(event: Event & { currentTarget: HTMLInputElement }) {
		const { value } = event.currentTarget;
		if (isDay(value) && value <= today()) show(value);
		else event.currentTarget.value = day;
	}

	/** The planned activity, and then the others. */
	function activities({ planned, sessions, has_plan }: TrainingDay): string {
		const lines = sessions.map(
			({ sport, minutes }) => `${SPORT_NAMES[sport]}, ${minutes}\u00a0min`
		);
		if (planned) {
			const { name, status, minutes, done_minutes } = planned;
			const result =
				status === 'skipped' ? 'saltata' : `${status === 'done' ? done_minutes : minutes}\u00a0min`;
			lines.unshift(`${name}, ${result}`);
		}
		return lines.join(' · ') || (has_plan ? 'Giorno di riposo' : 'Nessuna attività segnata');
	}

	const isTrained = ({ planned, sessions }: TrainingDay) =>
		planned?.status === 'done' || (sessions.length > 0 && (!planned || planned.status !== null));

	// A new day starts on today, whichever day was open before.
	function visited() {
		if (view.visited()) show(today());
	}
</script>

<svelte:document onvisibilitychange={visited} />

<svelte:head><title>{formatDayName(day)}, {formatDate(day)} · Papfit</title></svelte:head>

<Problem {task} />

{#snippet date()}
	<input type="date" aria-label="Giorno" required max={today()} value={day} onchange={pick} />
{/snippet}

<PeriodHeader
	title={formatDayName(day)}
	subtitle={date}
	previousLabel="Giorno precedente"
	nextLabel="Giorno successivo"
	onprevious={() => show(addDays(day, -1))}
	onnext={day < today() ? () => show(addDays(day, 1)) : undefined}
/>

{#if data}
	{const { diet, training, night, progress } = $derived(data)}
	<div class={{ stale: !view.isCurrent }}>
		{#if progress}<Dashboard {progress} />{/if}
		<div class="sections">
			<DaySection href={dayPath('/day/food', day)} name="Cibo">
				{#if diet.target_kcal !== null || diet.eaten_kcal > 0}
					{const [kcal, words] = $derived(formatLeft(diet))}
					<p class="kcal"><b>{kcal}</b> {words}</p>
				{:else}
					<p>Niente di segnato</p>
				{/if}
				{#if diet.target_kcal !== null}
					<Meter value={diet.eaten_kcal} max={diet.target_kcal} />
				{/if}
			</DaySection>
			<DaySection href={dayPath('/day/exercise', day)} name="Attività" done={isTrained(training)}>
				<p class="activities">{activities(training)}</p>
			</DaySection>
			<DaySection href={dayPath('/day/sleep', day)} name="Sonno" done={night !== undefined}>
				<p>{night ? formatRest(night) : 'Notte non ancora segnata'}</p>
			</DaySection>
		</div>
	</div>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	/* A quick answer never shows this. */
	.stale {
		opacity: 0.4;
		transition: opacity 150ms 200ms;
	}

	/* The date reads as text until it is tapped. */
	input {
		width: auto;
		height: 2.75rem;
		/* The area to tap reaches into the space below it. */
		margin: 0 0 -1.25rem;
		padding: 0;
		border: 0;
		background: none;
		color: var(--text-muted);
	}

	p {
		margin: 0;
		font-size: 0.9375rem;
		color: var(--text-muted);
	}

	.kcal {
		margin-bottom: 0.375rem;
	}

	/* A day with many activities must not push the page off the screen. */
	.activities {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
	}

	.sections > :global(:first-child) {
		border-top: 0;
	}

	b {
		margin-right: 0.125rem;
		color: var(--text);
		font-size: 1.25rem;
		font-weight: 500;
	}

	@media (min-width: 56rem) {
		.sections {
			display: grid;
			grid-template-columns: repeat(3, minmax(0, 1fr));
			gap: 3rem;
		}

		.sections > :global(*) {
			align-items: start;
			border-top: 0;
			padding-top: 0;
		}
	}
</style>
