<script lang="ts">
	import type { PlanOrigin } from '#lib/api.ts';

	let {
		plan,
		busy,
		onundo,
		onstandard
	}: {
		plan: PlanOrigin;
		busy: boolean;
		onundo: () => void;
		onstandard: () => void;
	} = $props();
</script>

<section>
	<h2>Ultima revisione</h2>
	<p class="prose">{plan.reason}</p>
	{#if plan.can_undo}
		<button class="quiet" disabled={busy} onclick={onundo}>Torna al piano precedente</button>
	{/if}
	<button class="quiet" disabled={busy} onclick={onstandard}>Usa il piano standard</button>
</section>

<style>
	p {
		margin-bottom: 0.5rem;
		white-space: pre-line;
	}

	button {
		margin-right: 1.25rem;
	}
</style>
