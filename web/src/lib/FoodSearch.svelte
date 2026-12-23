<script lang="ts">
	import { tick } from 'svelte';
	import { errorMessage, searchFoods, type Food, type QuickExtra } from '#lib/api.ts';
	import { formatKcal, formatNumber, parseNumber } from '#lib/format.ts';

	let { busy, onadd }: { busy: boolean; onadd: (extra: QuickExtra) => void } = $props();

	/** Long enough to type the next letter. */
	const PAUSE_MS = 200;
	const MIN_LETTERS = 2;
	const MAX_KCAL = 5000;

	let text = $state('');
	/** Missing until the first answer. Stays on screen while the next one loads. */
	let foods = $state.raw<Food[]>();
	let chosen = $state.raw<Food>();
	let amountText = $state('');
	let error = $state('');
	let timer: ReturnType<typeof setTimeout> | undefined;
	let searchField = $state<HTMLInputElement>();
	let amountField = $state<HTMLInputElement>();

	const amount = $derived(parseNumber(amountText));
	const kcal = $derived(
		chosen && amount !== null ? Math.round((chosen.kcal_per_100 * amount) / 100) : null
	);

	async function search() {
		const wanted = text.trim();
		try {
			const found = await searchFoods(wanted);
			// A slow answer must not replace the one for what was typed after it.
			if (wanted !== text.trim()) return;
			foods = found;
			error = '';
		} catch (problem) {
			if (wanted === text.trim()) error = errorMessage(problem);
		}
	}

	function typed() {
		clearTimeout(timer);
		error = '';
		if (text.trim().length < MIN_LETTERS) foods = undefined;
		else timer = setTimeout(search, PAUSE_MS);
	}

	async function choose(food: Food) {
		chosen = food;
		amountText = '';
		await tick();
		amountField?.focus();
	}

	/** Goes back to the results, to choose another one. */
	async function goBack() {
		chosen = undefined;
		error = '';
		await tick();
		searchField?.focus();
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		if (!chosen || busy) return;
		if (!amount || kcal === null) {
			error = 'Inserisci la quantità come numero, per esempio 5.';
		} else if (kcal > MAX_KCAL) {
			error = 'Controlla la quantità: le calorie sono troppe.';
		} else if (kcal === 0) {
			error = 'Questa quantità non ha calorie, quindi non serve segnarla.';
		} else {
			const label = chosen.brand ? `${chosen.name} ${chosen.brand}` : chosen.name;
			onadd({ name: `${label}, ${formatNumber(amount)} ${chosen.unit}`, kcal });
			chosen = foods = undefined;
			text = amountText = error = '';
		}
	}

	$effect(() => () => clearTimeout(timer));
</script>

<div class="search">
	{#if chosen}
		<form onsubmit={submit}>
			<p class="chosen">
				<span>
					{chosen.name}
					<small class="muted">
						{#if chosen.brand}{chosen.brand},{/if}
						{formatNumber(chosen.kcal_per_100)} kcal per 100 {chosen.unit}
					</small>
				</span>
				<button type="button" class="quiet" onclick={goBack}>Cambia</button>
			</p>
			<div class="amount">
				<label>
					{chosen.unit === 'g' ? 'Grammi' : 'Millilitri'}
					<input
						type="text"
						inputmode="decimal"
						autocomplete="off"
						required
						maxlength="6"
						bind:value={amountText}
						bind:this={amountField}
						oninput={() => (error = '')}
					/>
				</label>
				<output>{kcal === null ? '' : formatKcal(kcal)}</output>
				<button class="primary" aria-disabled={busy}>Aggiungi</button>
			</div>
		</form>
	{:else}
		<label>
			Cerca un alimento
			<input
				type="search"
				autocomplete="off"
				autocapitalize="off"
				spellcheck="false"
				enterkeyhint="search"
				maxlength="60"
				placeholder="per esempio nutella"
				bind:value={text}
				bind:this={searchField}
				oninput={typed}
			/>
		</label>
		{#if foods?.length}
			<ul aria-label="Alimenti trovati">
				{#each foods as food, index (index)}
					<li>
						<button onclick={() => choose(food)}>
							<span>
								{food.name}
								{#if food.brand}<small class="muted">{food.brand}</small>{/if}
							</span>
							<small class="muted">
								{formatNumber(food.kcal_per_100)} kcal per 100 {food.unit}
							</small>
						</button>
					</li>
				{/each}
			</ul>
			<p class="credits muted">
				Fonti: <a href="https://naehrwertdaten.ch/it/">Banca dati svizzera dei valori nutritivi</a>
				(USAV) e <a href="https://it.openfoodfacts.org">Open Food Facts</a>
				(<a href="https://opendatacommons.org/licenses/odbl/1-0/">ODbL</a>).
			</p>
		{/if}
		<div role="status">
			{#if foods?.length}
				<span class="unseen">Alimenti trovati: {foods.length}</span>
			{:else if foods}
				<p class="prose">
					Nessun risultato. Prova con una parola sola, o apri "Altro" e scrivi le calorie.
				</p>
			{/if}
		</div>
	{/if}
	{#if error}<p class="danger" role="alert">{error}</p>{/if}
</div>

<style>
	.search {
		max-width: 36rem;
		margin-bottom: 1rem;
	}

	ul {
		max-height: 20rem;
		margin: 0.5rem 0 0;
		padding: 0;
		overflow-y: auto;
		list-style: none;
	}

	li + li {
		border-top: 1px solid var(--border);
	}

	li button {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		width: 100%;
		padding: 0.5rem 0;
		border-radius: 0;
		font-weight: 400;
		text-align: left;
	}

	/* The ring would be cut off by the edge of the list. */
	li button:focus-visible {
		outline-offset: -2px;
	}

	span {
		min-width: 0;
		overflow-wrap: anywhere;
	}

	li button > small {
		flex: none;
	}

	small {
		font-size: 0.875rem;
	}

	.credits {
		margin: 0.5rem 0 0;
		font-size: 0.8125rem;
	}

	.prose,
	.danger {
		margin: 0.75rem 0 0;
	}

	.chosen {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		margin: 0 0 0.5rem;
	}

	.chosen span {
		font-weight: 500;
	}

	.chosen small {
		display: block;
		font-weight: 400;
	}

	.chosen button {
		flex: none;
	}

	.amount {
		display: grid;
		grid-template-columns: 6.5rem 1fr auto;
		align-items: end;
		gap: 0.75rem;
	}

	output {
		line-height: 3rem;
		font-weight: 500;
	}
</style>
