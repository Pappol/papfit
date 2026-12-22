<script lang="ts">
	import { getHealth, type Health } from '#lib/api.ts';

	let health = $state<Health>();
	let failed = $state(false);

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

	const formatTime = (time: string) =>
		new Date(time).toLocaleString('en-GB', { dateStyle: 'medium', timeStyle: 'short' });

	load();
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Papfit</title></svelte:head>

<h1>Server status</h1>

{#if failed}
	<section role="alert">
		<p class="danger">Can't reach the server.</p>
		<p>Check that Tailscale is connected on this device and that the Raspberry Pi is on.</p>
		<button onclick={load}>Try again</button>
	</section>
{:else if health}
	<section>
		<dl>
			<dt>Database</dt>
			<dd class={health.healthy ? 'good' : 'danger'}>
				{health.healthy ? 'Working' : 'Not readable'}
			</dd>
			<dt>Last backup</dt>
			<dd class={health.backup_overdue ? 'warning' : undefined}>
				{health.last_backup_at ? formatTime(health.last_backup_at) : 'None yet'}
				{#if health.backup_overdue && health.last_backup_at}(overdue){/if}
			</dd>
			<dt>Version</dt>
			<dd>{health.version}</dd>
		</dl>
	</section>
{:else}
	<p class="muted">Connecting…</p>
{/if}

<style>
	h1 {
		margin-block: 1rem;
		font-size: 1.5rem;
	}

	section {
		padding: 1rem;
		border: 1px solid var(--border);
		border-radius: 0.75rem;
		background: var(--surface);
	}

	dl {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 0.75rem 1.5rem;
		margin: 0;
	}

	dt,
	.muted {
		color: var(--text-muted);
	}

	dd {
		margin: 0;
		text-align: right;
	}

	p:first-child {
		margin-top: 0;
	}

	.good {
		color: var(--accent);
	}

	.warning {
		color: var(--warning);
	}

	.danger {
		color: var(--danger);
	}

	button {
		min-height: 2.75rem;
		padding-inline: 1.25rem;
		border: 0;
		border-radius: 0.5rem;
		background: var(--accent);
		color: var(--surface);
		font: inherit;
		font-weight: 600;
	}
</style>
