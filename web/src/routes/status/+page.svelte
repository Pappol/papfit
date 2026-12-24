<script lang="ts">
	import { getHealth, type Health } from '#lib/api.ts';
	import { formatTime } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import LinkRow from '#lib/LinkRow.svelte';
	import { source } from '#lib/source.svelte.ts';
	import ThemePicker from '#lib/ThemePicker.svelte';

	let health = $state<Health>();
	let failed = $state(false);
	const isFine = $derived(health?.healthy && !health.backup_overdue);

	async function load() {
		try {
			health = await getHealth();
			failed = false;
		} catch {
			failed = true;
		}
	}

	// iOS keeps a Home Screen app in memory, so refresh when it comes back into view.
	function refreshWhenVisible() {
		if (document.visibilityState === 'visible') load();
	}

	load();
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Impostazioni · Papfit</title></svelte:head>

<h1>Impostazioni</h1>

<section class="links">
	<LinkRow href="/notifications" name="Promemoria" />
	<LinkRow href="/status/example" name="Dati di esempio" value={source.isExample ? 'Attivi' : ''} />
</section>

<section>
	<h2>Aspetto</h2>
	<ThemePicker />
</section>

<section>
	{#if failed}
		<h2>Server</h2>
		<div role="alert">
			<p class="danger">Il server non risponde.</p>
			<p class="prose">
				Controlla che Tailscale sia connesso su questo dispositivo e che il Raspberry Pi sia acceso.
			</p>
			<button class="quiet" onclick={load}>Riprova</button>
		</div>
	{:else if health}
		<!-- A problem has to be seen without a tap. -->
		<details open={!isFine}>
			<summary>
				<h2>Server</h2>
				<span class="muted">{isFine ? 'Tutto a posto' : 'Da controllare'}</span>
				<Icon name="down" size={16} />
			</summary>
			<dl>
				<div class="row">
					<dt>Database</dt>
					<dd class={{ danger: !health.healthy }}>
						{#if health.healthy}<Icon name="check" size={18} />{/if}
						{health.healthy ? 'Funzionante' : 'Non leggibile'}
					</dd>
				</div>
				<div class="row">
					<dt>Ultimo backup</dt>
					<dd class={{ danger: health.backup_overdue }}>
						{health.last_backup_at ? formatTime(health.last_backup_at) : 'Ancora nessuno'}
						{#if health.backup_overdue && health.last_backup_at}(in ritardo){/if}
					</dd>
				</div>
				<div class="row">
					<dt>Versione</dt>
					<dd>{health.version}</dd>
				</div>
			</dl>
		</details>
	{:else}
		<p class="muted">Connessione…</p>
	{/if}
</section>

<style>
	summary h2 {
		flex: 1;
		margin: 0;
	}

	summary .muted {
		font-weight: 400;
	}

	dl {
		max-width: 32rem;
		margin: 0;
	}

	.row {
		min-height: 3.25rem;
	}

	.row + .row {
		border-top: 1px solid var(--border);
	}

	dt {
		color: var(--text-muted);
	}

	dd {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		margin: 0;
		text-align: right;
	}

	dd :global(svg) {
		color: var(--green);
	}
</style>
