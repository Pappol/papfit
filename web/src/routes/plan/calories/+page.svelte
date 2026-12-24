<script lang="ts">
	import { getDietPlan, startStandardPlan, undoDietPlan } from '#lib/api.ts';
	import AiReason from '#lib/AiReason.svelte';
	import BodyForm from '#lib/BodyForm.svelte';
	import { ACTIVITY_NAMES, formatKcal, formatNumber, SEX_NAMES, today } from '#lib/format.ts';
	import Problem from '#lib/Problem.svelte';
	import { isOutdated } from '#lib/plans.ts';
	import { View } from '#lib/view.svelte.ts';

	const view = new View(getDietPlan);
	const { task } = view;
	const diet = $derived(view.data);
	let editingBody = $state(false);

	const start = () => view.save(() => startStandardPlan(today()));

	async function bodySaved() {
		await view.load();
		editingBody = false;
	}
</script>

<svelte:head><title>Calorie · Papfit</title></svelte:head>

<h1 class="unseen">Calorie</h1>

<Problem {task} />

{#if diet}
	{const { body, needs, plan } = $derived(diet)}
	<section>
		{#if needs}
			<p class="figure">
				{formatNumber(Math.round(plan?.reason ? plan.target_kcal : needs.target_kcal))}
				<small>kcal al giorno</small>
			</p>
			<dl class="stats">
				<div>
					<dt>Consumo stimato</dt>
					<dd>{formatKcal(needs.maintenance_kcal)}</dd>
				</div>
			</dl>
		{:else if body}
			<p class="prose">
				Per calcolare le tue calorie giornaliere servono anche peso, altezza e peso obiettivo.
			</p>
			<a class="primary" href="/weight">Inserisci peso e obiettivo</a>
		{:else}
			<p class="prose">Inserisci alcuni dati per calcolare le tue calorie giornaliere.</p>
		{/if}

		{#if needs && (!plan || isOutdated(diet))}
			<div class="start">
				{#if plan}
					<p>
						Il tuo piano è da {formatKcal(plan.target_kcal)}. Puoi adattare le porzioni al nuovo
						valore.
					</p>
					<p class="prose">
						I pasti già segnati restano come sono, i piatti cambiati tornano quelli del piano.
					</p>
				{:else}
					<p class="prose">
						Una settimana standard di piatti italiani semplici, con porzioni adatte alle tue
						calorie.
					</p>
				{/if}
				<button class="primary" disabled={view.busy} onclick={start}>
					{plan ? 'Adatta il piano' : 'Inizia il piano standard'}
				</button>
			</div>
		{/if}
	</section>

	{#if plan?.reason}
		<AiReason
			{plan}
			busy={view.busy}
			onundo={() => view.save(() => undoDietPlan(today(), plan.id))}
			onstandard={start}
		/>
	{/if}

	<section>
		{#if body && !editingBody}
			<div class="row">
				<h2>I tuoi dati</h2>
				<button class="quiet" aria-label="Modifica i dati" onclick={() => (editingBody = true)}>
					Modifica
				</button>
			</div>
			<p class="muted">
				{SEX_NAMES[body.sex]}, {body.birth_year}<br />
				{ACTIVITY_NAMES[body.activity]}
			</p>
		{:else}
			<h2>I tuoi dati</h2>
			<BodyForm
				{body}
				onsaved={bodySaved}
				oncancel={body ? () => (editingBody = false) : undefined}
			/>
		{/if}
	</section>

	<section>
		<p class="prose">
			È una stima, non un consiglio medico. Chiedi prima al medico in caso di gravidanza,
			allattamento o problemi di salute.
		</p>
	</section>
{:else if !task.error}
	<p class="muted">Caricamento…</p>
{/if}

<style>
	.stats {
		margin-top: 1.5rem;
	}

	.start {
		margin-top: 1.75rem;
	}

	.row h2 {
		margin: 0;
	}
</style>
