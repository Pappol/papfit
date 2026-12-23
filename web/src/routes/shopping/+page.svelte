<script lang="ts">
	import {
		getShopping,
		saveBought,
		startShopping,
		type Shopping,
		type ShoppingItem
	} from '#lib/api.ts';
	import { addDays, formatDay, today, WEEKDAYS, weekdayIndex } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import Problem from '#lib/Problem.svelte';
	import Ring from '#lib/Ring.svelte';
	import { Task } from '#lib/task.svelte.ts';

	const MAX_DAYS = 7;

	let shopping = $state.raw<Shopping>();
	/** Ticks that are still being saved. In a shop the connection can be slow. */
	let saving = $state<Record<string, boolean>>({});
	let choosing = $state(false);
	let startsIn = $state(0);
	let days = $state(MAX_DAYS);
	const task = new Task();

	const list = $derived(shopping?.list);
	const over = $derived(list && list.ends_on < today());
	const isBought = ({ food, bought }: ShoppingItem) => saving[food] ?? bought;
	const left = $derived(list?.items.filter((item) => !isBought(item)).length ?? 0);

	/** What was ticked before this visit goes to the end. Later ticks stay in place, because a list that
	    moves after a tap makes the next one miss. */
	let sorted = $state.raw<string[]>([]);
	/** Whether to sort again with the next answer, on a new visit or for a new list. */
	let sorting = true;
	const groups = $derived.by(() => {
		const isOld = ({ food }: ShoppingItem) => sorted.includes(food);
		const items = list?.items ?? [];
		return { open: items.filter((item) => !isOld(item)), old: items.filter(isOld) };
	});

	function sortBought() {
		sorted = shopping?.list?.items.filter(({ bought }) => bought).map(({ food }) => food) ?? [];
	}

	const date = (day: string) => formatDay(day, { day: 'numeric', month: 'long' });

	const startLabel = (day: string, i: number) =>
		(['Oggi', 'Domani'][i] ?? WEEKDAYS[weekdayIndex(day)]) +
		`, ${formatDay(day, { day: 'numeric', month: 'short' })}`;

	async function refresh() {
		const received = await getShopping();
		// Ticks made while this was loading are newer.
		if (Object.keys(saving).length > 0) return;
		shopping = received;
		if (sorting) sortBought();
		sorting = false;
	}

	function setBought(food: string, bought: boolean) {
		if (!shopping?.list) return;
		const items = shopping.list.items.map((i) => (i.food === food ? { ...i, bought } : i));
		shopping = { ...shopping, list: { ...shopping.list, items } };
	}

	/** Shows the tick at once, and takes it back if it cannot be saved. */
	function toggle(item: ShoppingItem) {
		const { food } = item;
		if (food in saving) return;
		const bought = !item.bought;
		task.run(async () => {
			saving[food] = bought;
			try {
				await saveBought(food, bought);
				setBought(food, bought);
			} finally {
				delete saving[food];
			}
		});
	}

	function start(event: SubmitEvent) {
		event.preventDefault();
		if (task.busy) return;
		task.run(async () => {
			await startShopping(addDays(today(), startsIn), days);
			sorting = true;
			await refresh();
			choosing = false;
		});
	}

	function refreshWhenVisible() {
		if (document.visibilityState !== 'visible' || task.busy) return;
		sorting = true;
		task.refresh(refresh);
	}

	task.run(refresh);
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Lista della spesa · Papfit</title></svelte:head>

<Problem {task} />

{#snippet items(items: ShoppingItem[])}
	<ul>
		{#each items as item (item.food)}
			{const bought = $derived(isBought(item))}
			<li>
				<button class={{ bought }} aria-pressed={bought} onclick={() => toggle(item)}>
					<Ring status={bought ? 'done' : null} />
					<span class="food">{item.food}</span>
					<span class="amount">{item.amount}</span>
				</button>
			</li>
		{/each}
	</ul>
{/snippet}

<div class="columns">
	<div>
		<h1 class="unseen">Lista della spesa</h1>

		{#if shopping}
			{#if list}
				<p class="figure">
					{#if left}
						{left} <small>{left === 1 ? 'cosa' : 'cose'} da comprare</small>
					{:else}
						<small>Hai preso tutto.</small>
					{/if}
				</p>
				<p class="prose">
					{#if over}
						Questa lista è finita in data {date(list.ends_on)}.
					{:else}
						Pasti: {date(list.starts_on)}{list.ends_on === list.starts_on
							? ''
							: ` – ${date(list.ends_on)}`}. Se cambi un piatto, la lista si aggiorna.
					{/if}
				</p>
			{:else if shopping.has_plan}
				<p class="prose">
					Scegli i giorni: Papfit somma gli ingredienti di tutti i pasti del piano, e tu spunti
					quello che hai preso.
				</p>
			{:else}
				<p class="prose">La lista nasce dal piano pasti, che non è ancora iniziato.</p>
				<a class="action" href="/plan">Vai al piano pasti</a>
			{/if}

			{#if shopping.has_plan && (!list || over || choosing)}
				<form onsubmit={start}>
					<label>
						Primo giorno
						<select bind:value={startsIn}>
							{#each { length: MAX_DAYS + 1 }, i}
								<option value={i}>{startLabel(addDays(today(), i), i)}</option>
							{/each}
						</select>
					</label>
					<label>
						Durata
						<select bind:value={days}>
							{#each { length: MAX_DAYS }, i}
								<option value={i + 1}>{i + 1} {i ? 'giorni' : 'giorno'}</option>
							{/each}
						</select>
					</label>
					<button class="primary" disabled={task.busy}>Crea la lista</button>
				</form>
				{#if choosing && !over}
					<p class="prose">La nuova lista prende il posto di questa, e riparte senza spunte.</p>
					<button class="quiet" onclick={() => (choosing = false)}>Annulla</button>
				{/if}
			{:else if list}
				<button class="quiet" onclick={() => (choosing = true)}>Nuova lista</button>
			{/if}
		{:else if !task.error}
			<p class="muted">Caricamento…</p>
		{/if}
	</div>

	{#if list}
		<div>
			{@render items(groups.open)}
			{#if groups.old.length}
				<details>
					<summary>Già presi: {groups.old.length} <Icon name="down" size={16} /></summary>
					{@render items(groups.old)}
				</details>
			{/if}
			<p class="prose">
				Per i cibi in scatola conta il peso sgocciolato, scritto sulla confezione.
			</p>
		</div>
	{/if}
</div>

<style>
	.figure + .prose {
		margin-top: 1rem;
	}

	form {
		display: grid;
		grid-template-columns: 3fr 2fr;
		gap: 0.75rem;
		max-width: 32rem;
		margin-block: 1.25rem 0.75rem;
	}

	form button {
		grid-column: 1 / -1;
	}

	details {
		margin-bottom: 1rem;
		border-top: 1px solid var(--border);
	}

	ul {
		margin: 0 0 1rem;
		padding: 0;
		list-style: none;
	}

	li + li {
		border-top: 1px solid var(--border);
	}

	li button {
		display: flex;
		align-items: center;
		gap: 0.875rem;
		width: 100%;
		min-height: 3.5rem;
		padding: 0.5rem 0;
		border-radius: 0;
		font-weight: 400;
		text-align: left;
	}

	.food {
		flex: 1;
		min-width: 0;
		overflow-wrap: anywhere;
	}

	.amount {
		max-width: 45%;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}

	.bought .food,
	.bought .amount {
		color: var(--text-muted);
		font-weight: 400;
		text-decoration: line-through;
	}
</style>
