<script lang="ts">
	import type { Night } from '#lib/api.ts';
	import { formatRest } from '#lib/format.ts';
	import SleepForm from '#lib/SleepForm.svelte';

	let { day, night, onsaved }: { day: string; night?: Night; onsaved: () => Promise<void> } =
		$props();

	let editing = $state(false);

	async function saved() {
		await onsaved();
		editing = false;
	}
</script>

<section>
	<div class="row">
		<h2>Sonno</h2>
		<a href="/sleep">Grafici</a>
	</div>
	{#if editing}
		<SleepForm {day} {night} onsaved={saved} oncancel={() => (editing = false)} />
	{:else}
		<div class="row">
			<span class={{ muted: !night }}>
				{night ? formatRest(night) : 'Notte non ancora segnata'}
			</span>
			<button
				class="quiet"
				aria-label={night ? 'Modifica il sonno' : 'Segna il sonno'}
				onclick={() => (editing = true)}
			>
				{night ? 'Modifica' : 'Segna'}
			</button>
		</div>
	{/if}
</section>

<style>
	h2 {
		margin: 0;
	}

	a {
		color: var(--text-muted);
		font-size: 0.875rem;
		line-height: 2.75rem;
	}
</style>
