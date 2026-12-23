export type Health = {
	healthy: boolean;
	version: string;
	last_backup_at: string | null;
	backup_overdue: boolean;
};

export type WeighIn = { day: string; kg: number; trend_kg: number };

export type Goal = { height_cm: number; target_kg: number };

export type Milestone = {
	lost_kg: number;
	kg: number;
	is_goal: boolean;
	reached_on: string | null;
};

export type Weight = {
	weigh_ins: WeighIn[];
	goal: Goal | null;
	weekly_change_kg: number | null;
	goal_forecast: string | null;
	milestones: Milestone[];
};

export type Body = {
	sex: 'female' | 'male';
	birth_year: number;
	activity: 'low' | 'light' | 'moderate';
};

export type MealKind = 'breakfast' | 'morning_snack' | 'lunch' | 'afternoon_snack' | 'dinner';

export type PlannedMeal = {
	meal: MealKind;
	name: string;
	items: { food: string; amount: string; kcal: number }[];
};

export type DietPlan = {
	body: Body | null;
	needs: { maintenance_kcal: number; target_kcal: number } | null;
	/** The week starts on Monday. */
	plan: { starts_on: string; target_kcal: number; week: PlannedMeal[][] } | null;
};

export type MealStatus = 'eaten' | 'skipped';

export type DayMeal = PlannedMeal & { kcal: number; status: MealStatus | null };

export type Extra = { id: number; name: string | null; kcal: number };

export type Day = {
	target_kcal: number | null;
	eaten_kcal: number;
	meals: DayMeal[];
	extras: Extra[];
};

export type Schedule = {
	enabled: boolean;
	/** Local time, such as 07:30. */
	time: string;
	/** Monday is 1 and Sunday is 7. */
	weekdays: number[];
};

export type Reminder = Schedule & { kind: 'log_meals' | 'weigh_in' };

export type Notifications = { public_key: string; reminders: Reminder[] };

export type Device = {
	endpoint: string;
	p256dh: string;
	auth: string;
	app_url: string;
	timezone: string;
};

/** An error whose message can be shown to the user. */
export class ApiError extends Error {}

async function request(method: string, path: string, body?: unknown): Promise<Response> {
	try {
		return await fetch(`/api/v1${path}`, {
			method,
			headers: body === undefined ? undefined : { 'content-type': 'application/json' },
			body: body === undefined ? undefined : JSON.stringify(body),
			signal: AbortSignal.timeout(10_000)
		});
	} catch {
		throw new ApiError('Il server non risponde. Controlla che Tailscale sia connesso.');
	}
}

async function send(method: string, path: string, body?: unknown): Promise<Response> {
	const response = await request(method, path, body);
	if (response.ok) return response;
	const problem = await response.json().catch(() => null);
	throw new ApiError(problem?.error ?? `Il server ha risposto con l'errore ${response.status}.`);
}

export async function getHealth(): Promise<Health> {
	const response = await request('GET', '/health');
	// An unhealthy server answers 503 but still sends its report.
	if (!response.ok && response.status !== 503) {
		throw new ApiError(`Il server ha risposto con l'errore ${response.status}.`);
	}
	return response.json();
}

export async function getWeight(): Promise<Weight> {
	return (await send('GET', '/weight')).json();
}

export async function saveWeighIn(day: string, kg: number) {
	await send('PUT', `/weight/${day}`, { kg });
}

export async function deleteWeighIn(day: string) {
	await send('DELETE', `/weight/${day}`);
}

export async function saveGoal(goal: Goal) {
	await send('PUT', '/goal', goal);
}

export async function saveBody(body: Body) {
	await send('PUT', '/body', body);
}

export async function getDietPlan(): Promise<DietPlan> {
	return (await send('GET', '/diet/plan')).json();
}

export async function startStandardPlan(starts_on: string) {
	await send('POST', '/diet/plan/standard', { starts_on });
}

export async function getDay(day: string): Promise<Day> {
	return (await send('GET', `/diet/days/${day}`)).json();
}

/** Without a status, the meal goes back to being only planned. */
export async function logMeal(day: string, meal: MealKind, status: MealStatus | null) {
	const path = `/diet/days/${day}/meals/${meal}`;
	await (status ? send('PUT', path, { status }) : send('DELETE', path));
}

export async function addExtra(day: string, name: string, kcal: number) {
	await send('POST', `/diet/days/${day}/extras`, { name, kcal });
}

export async function deleteExtra(id: number) {
	await send('DELETE', `/diet/extras/${id}`);
}

export async function getNotifications(): Promise<Notifications> {
	return (await send('GET', '/notifications')).json();
}

export async function saveDevice(device: Device) {
	await send('PUT', '/notifications/device', device);
}

export async function deleteDevice(endpoint: string) {
	await send('DELETE', '/notifications/device', { endpoint });
}

export async function sendTestNotification(endpoint: string) {
	await send('POST', '/notifications/test', { endpoint });
}

export async function saveReminder(kind: Reminder['kind'], schedule: Schedule) {
	await send('PUT', `/notifications/reminders/${kind}`, schedule);
}

export function errorMessage(problem: unknown): string {
	return problem instanceof ApiError ? problem.message : 'Si è verificato un errore.';
}
