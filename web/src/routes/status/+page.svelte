<script lang="ts">
	import { getHealth, type Health } from '#lib/api.ts';
	import Icon from '#lib/Icon.svelte';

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

<svelte:head><title>Server status · Papfit</title></svelte:head>

<h1>Server status</h1>

{#if failed}
	<div role="alert">
		<p class="danger">Can't reach the server.</p>
		<p class="prose">
			Check that Tailscale is connected on this device and that the Raspberry Pi is on.
		</p>
		<button class="quiet" onclick={load}>Try again</button>
	</div>
{:else if health}
	<dl>
		<div class="row">
			<dt>Database</dt>
			<dd class={{ danger: !health.healthy }}>
				{#if health.healthy}<Icon name="check" size={18} />{/if}
				{health.healthy ? 'Working' : 'Not readable'}
			</dd>
		</div>
		<div class="row">
			<dt>Last backup</dt>
			<dd class={{ danger: health.backup_overdue }}>
				{health.last_backup_at ? formatTime(health.last_backup_at) : 'None yet'}
				{#if health.backup_overdue && health.last_backup_at}(overdue){/if}
			</dd>
		</div>
		<div class="row">
			<dt>Version</dt>
			<dd>{health.version}</dd>
		</div>
	</dl>
{:else}
	<p class="muted">Connecting…</p>
{/if}

<style>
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
