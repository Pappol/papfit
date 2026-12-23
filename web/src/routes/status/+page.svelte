<script lang="ts">
	import { getHealth, startExample, stopExample, type Health } from '#lib/api.ts';
	import { formatTime, today } from '#lib/format.ts';
	import Icon from '#lib/Icon.svelte';
	import Problem from '#lib/Problem.svelte';
	import { source } from '#lib/source.svelte.ts';
	import { Task } from '#lib/task.svelte.ts';
	import ThemePicker from '#lib/ThemePicker.svelte';

	let health = $state<Health>();
	let failed = $state(false);
	const task = new Task();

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

	/** Loads the app again, because every page still holds the other data. */
	const switchTo = (change: () => Promise<void>) =>
		task.run(async () => {
			await change();
			location.assign('/');
		});

	load();
</script>

<svelte:document onvisibilitychange={refreshWhenVisible} />

<svelte:head><title>Impostazioni · Papfit</title></svelte:head>

<h1>Impostazioni</h1>

<Problem {task} />

<section>
	<h2>Promemoria</h2>
	<p class="prose">
		Scegli quando ricevere i promemoria e attiva le notifiche su questo dispositivo.
	</p>
	<p><a href="/notifications">Vai ai promemoria</a></p>
</section>

<section>
	<h2>Aspetto</h2>
	<ThemePicker />
</section>

<section>
	<h2>Dati di esempio</h2>
	{#if source.isExample}
		<p class="prose">
			Quello che vedi è inventato. I tuoi dati sono al sicuro, a parte. Quando torni ai tuoi dati,
			l'esempio viene eliminato insieme a quello che hai segnato qui. Succede anche quando Papfit si
			riavvia, per esempio per un aggiornamento.
		</p>
		<button class="primary" disabled={task.busy} onclick={() => switchTo(stopExample)}>
			Torna ai tuoi dati
		</button>
	{:else}
		<p class="prose">
			Prova Papfit con dodici settimane di dati inventati: pasti, extra, attività, peso e sonno.
			Puoi modificare tutto liberamente, perché i tuoi dati restano a parte. I promemoria continuano
			a seguire i tuoi dati veri.
		</p>
		<button
			class="quiet"
			disabled={task.busy}
			onclick={() => switchTo(() => startExample(today()))}
		>
			{task.busy ? 'Preparazione…' : 'Prova con dati di esempio'}
		</button>
	{/if}
</section>

<section>
	<h2>Stato del server</h2>

	{#if failed}
		<div role="alert">
			<p class="danger">Il server non risponde.</p>
			<p class="prose">
				Controlla che Tailscale sia connesso su questo dispositivo e che il Raspberry Pi sia acceso.
			</p>
			<button class="quiet" onclick={load}>Riprova</button>
		</div>
	{:else if health}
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
	{:else}
		<p class="muted">Connessione…</p>
	{/if}
</section>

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
