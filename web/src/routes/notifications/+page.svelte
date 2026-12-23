<script lang="ts">
	import {
		ApiError,
		getNotifications,
		sendTestNotification,
		type Notifications
	} from '#lib/api.ts';
	import { currentSubscription, support, turnOff, turnOn } from '#lib/push.ts';
	import Problem from '#lib/Problem.svelte';
	import ReminderForm from '#lib/ReminderForm.svelte';

	import { Task } from '#lib/task.svelte.ts';

	const supported = support();

	let notifications = $state.raw<Notifications>();
	/** Undefined until the browser has answered. */
	let subscription = $state.raw<PushSubscription | null>();
	const task = new Task();
	let message = $state('');

	const load = () =>
		task.run(async () => {
			subscription = await currentSubscription();
			notifications = await getNotifications();
		});

	const enable = () =>
		task.run(async () => {
			subscription = await turnOn();
			if (!subscription) {
				throw new ApiError(
					'Le notifiche sono bloccate. Consentile per Papfit nelle impostazioni di questo dispositivo, poi riprova.'
				);
			}
		});

	const disable = () =>
		task.run(async () => {
			if (subscription) await turnOff(subscription);
			subscription = null;
			message = '';
		});

	const test = () =>
		task.run(async () => {
			message = '';
			if (!subscription) return;
			await sendTestNotification(subscription.endpoint);
			message = 'Inviata. Dovrebbe arrivare entro pochi secondi.';
		});

	load();
</script>

<svelte:head><title>Promemoria · Papfit</title></svelte:head>

<Problem {task} />

<div class="columns">
	<section>
		<h1>Promemoria</h1>
		<h2>Questo dispositivo</h2>
		{#if supported === 'needs-home-screen'}
			<p class="prose">Per ricevere le notifiche, apri Papfit dalla schermata Home:</p>
			<ol>
				<li>
					In Safari, tocca <strong>Condividi</strong>, poi
					<strong>Aggiungi alla schermata Home</strong>.
				</li>
				<li>Apri Papfit dalla nuova icona e torna su questa pagina.</li>
			</ol>
		{:else if supported === 'unsupported'}
			<p class="prose">
				Questo browser non può mostrare notifiche qui. Serve un indirizzo sicuro, come quello di
				Tailscale che inizia con https.
			</p>
		{:else if subscription}
			<p>Le notifiche sono attive.</p>
			<div class="buttons">
				<button class="primary" disabled={task.busy} onclick={test}>Invia una prova</button>
				<button class="quiet" disabled={task.busy} onclick={disable}>Disattiva</button>
			</div>
		{:else if subscription === undefined}
			<p class="muted">Caricamento…</p>
		{:else}
			<p>Le notifiche sono disattivate.</p>
			<button class="primary" disabled={task.busy} onclick={enable}>Attiva</button>
		{/if}
		{#if message}
			<p class="muted" role="status">{message}</p>
		{/if}
	</section>

	<div class="reminders">
		{#each notifications?.reminders ?? [] as reminder (reminder.kind)}
			<section>
				<ReminderForm {reminder} />
			</section>
		{/each}
	</div>
</div>

<style>
	.buttons {
		display: flex;
		gap: 1.5rem;
	}

	.buttons + p,
	button + p {
		margin-top: 0.75rem;
	}

	ol {
		margin: 0;
		padding-left: 1.25rem;
	}

	li + li {
		margin-top: 0.5rem;
	}

	/* On a phone the two columns are one list, so the first reminder needs its line too. */
	@media (max-width: 55.99rem) {
		.reminders {
			padding-top: 1.75rem;
			border-top: 1px solid var(--border);
		}
	}
</style>
