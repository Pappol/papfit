import { source } from '#lib/source.svelte.ts';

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

export type PlanOrigin = {
	/** Why an AI model wrote the plan. Missing for standard plans. */
	reason: string | null;
	can_undo: boolean;
};

export type DietPlan = {
	body: Body | null;
	needs: { maintenance_kcal: number; target_kcal: number } | null;
	/** The week starts on Monday. */
	plan: ({ starts_on: string; target_kcal: number; week: PlannedMeal[][] } & PlanOrigin) | null;
};

export type MealStatus = 'eaten' | 'skipped';

export type DayMeal = PlannedMeal & {
	kcal: number;
	status: MealStatus | null;
	/** The dish of the plan that the user replaced with this one. */
	swapped_from: string | null;
};

export type QuickExtra = { name: string; kcal: number };

export type Food = {
	name: string;
	brand: string | null;
	/** In 100 g, or in 100 ml if that is the unit. */
	kcal_per_100: number;
	unit: 'g' | 'ml';
};

export type Extra = { id: number; name: string | null; kcal: number };

export type Day = {
	target_kcal: number | null;
	eaten_kcal: number;
	meals: DayMeal[];
	extras: Extra[];
};

export type ShoppingItem = { food: string; amount: string; bought: boolean };

export type Shopping = {
	has_plan: boolean;
	list: { starts_on: string; ends_on: string; items: ShoppingItem[] } | null;
};

export type Sport = 'walking' | 'cycling' | 'home' | 'running' | 'swimming' | 'other';

export type Season = 'warm' | 'cold';

export type Workout = { sport: Sport; name: string; minutes: number; steps: string[] };

export type TrainingStatus = {
	plan:
		| ({ starts_on: string; level: number; season: Season; week: (Workout | null)[] } & PlanOrigin)
		| null;
	levels: number;
	season: Season;
	suggested_level: number | null;
};

export type WorkoutStatus = 'done' | 'skipped';

export type DayWorkout = Workout & {
	status: WorkoutStatus | null;
	done_minutes: number;
	kcal: number | null;
};

/** Something done outside the plan. */
export type Session = { id: number; sport: Sport; minutes: number; kcal: number | null };

export type TrainingDay = {
	day: string;
	planned: DayWorkout | null;
	sessions: Session[];
	has_plan: boolean;
};

export type Rest = {
	minutes: number;
	/** How good it felt, from 1 to 5. */
	quality: number;
};

/** Belongs to the day it ended on. */
export type Night = Rest & { day: string };

export type Sleep = { nights: Night[]; min_minutes: number };

export type Report = {
	from: string;
	to: string;
	weight: {
		trend_kg: number;
		change_kg: number | null;
		to_goal_kg: number | null;
		milestones: Milestone[];
	} | null;
	diet: {
		planned_meals: number;
		eaten_meals: number;
		skipped_meals: number;
		extras: number;
		extras_kcal: number;
		/** Only days with every meal logged count towards the averages. */
		complete_days: number;
		average_kcal: number | null;
		average_target_kcal: number | null;
	};
	training: { planned: number; done: number; minutes: number; kcal: number };
	sleep: {
		nights: number;
		average_minutes: number;
		average_quality: number;
		min_minutes: number;
		enough_nights: number;
	} | null;
};

export type Schedule = {
	enabled: boolean;
	/** Local time, such as 07:30. */
	time: string;
	/** Monday is 1 and Sunday is 7. */
	weekdays: number[];
};

export type Reminder = Schedule & {
	kind: 'log_meals' | 'log_sleep' | 'weekly_report' | 'weigh_in';
};

export type Notifications = { public_key: string; reminders: Reminder[] };

export type Device = {
	endpoint: string;
	p256dh: string;
	auth: string;
	app_url: string;
	timezone: string;
};

/** An error whose message can be shown to the user. */
export type PatternGroup = { days: number; average: number | null };

export type Pattern = {
	question:
		| 'short_night_extras'
		| 'short_night_workouts'
		| 'active_day_sleep'
		| 'extras_day_quality'
		| 'weekend_extras';
	answer: 'too_few_days' | 'unclear' | 'different';
	with: PatternGroup;
	without: PatternGroup;
};

export type Patterns = {
	patterns: Pattern[];
	/** How many days each group needs. */
	min_days: number;
	min_sleep_minutes: number;
};

export class ApiError extends Error {}

async function request(method: string, path: string, body?: unknown): Promise<Response> {
	let response: Response;
	try {
		response = await fetch(`/api/v1${path}`, {
			method,
			headers: {
				...source.headers,
				...(body === undefined ? {} : { 'content-type': 'application/json' })
			},
			body: body === undefined ? undefined : JSON.stringify(body),
			signal: AbortSignal.timeout(10_000)
		});
	} catch {
		throw new ApiError('Il server non risponde. Controlla che Tailscale sia connesso.');
	}
	if (source.update(response)) {
		// Everything on screen belongs to the other data. Never answers, because the page goes away.
		location.reload();
		return new Promise(() => {});
	}
	return response;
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

export async function undoDietPlan(starts_on: string) {
	await send('POST', '/diet/plan/undo', { starts_on });
}

export async function getDay(day: string): Promise<Day> {
	return (await send('GET', `/diet/days/${day}`)).json();
}

/** Seven days in a row, starting with this one. */
export async function getNextDays(day: string): Promise<Day[]> {
	return (await send('GET', `/diet/days/${day}/week`)).json();
}

export async function getAlternatives(day: string, meal: MealKind): Promise<PlannedMeal[]> {
	return (await send('GET', `/diet/days/${day}/meals/${meal}/alternatives`)).json();
}

/** Without a name, the meal goes back to the dish of the plan. */
export async function swapMeal(day: string, meal: MealKind, name: string | null) {
	const path = `/diet/days/${day}/meals/${meal}/swap`;
	await (name === null ? send('DELETE', path) : send('PUT', path, { name }));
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

export async function getQuickExtras(): Promise<QuickExtra[]> {
	return (await send('GET', '/diet/quick-extras')).json();
}

/** The best match first. */
export async function searchFoods(query: string): Promise<Food[]> {
	return (await send('GET', `/foods?q=${encodeURIComponent(query)}`)).json();
}

export async function getShopping(): Promise<Shopping> {
	return (await send('GET', '/diet/shopping')).json();
}

export async function startShopping(starts_on: string, days: number) {
	await send('PUT', '/diet/shopping', { starts_on, days });
}

export async function saveBought(food: string, bought: boolean) {
	await send('PUT', '/diet/shopping/bought', { food, bought });
}

export async function getTrainingPlan(): Promise<TrainingStatus> {
	return (await send('GET', '/training/plan')).json();
}

export async function startTrainingPlan(starts_on: string, level: number) {
	await send('POST', '/training/plan/standard', { starts_on, level });
}

export async function undoTrainingPlan(starts_on: string) {
	await send('POST', '/training/plan/undo', { starts_on });
}

export async function getTrainingDay(day: string): Promise<TrainingDay> {
	return (await send('GET', `/training/days/${day}`)).json();
}

/** The week that the day is in, starting on Monday. */
export async function getTrainingWeek(day: string): Promise<TrainingDay[]> {
	return (await send('GET', `/training/weeks/${day}`)).json();
}

/** Without a status, the workout goes back to being only planned. */
export async function logWorkout(day: string, status: WorkoutStatus | null, minutes?: number) {
	const path = `/training/days/${day}/planned`;
	await (status ? send('PUT', path, { status, minutes }) : send('DELETE', path));
}

export async function addSession(day: string, sport: Sport, minutes: number) {
	await send('POST', `/training/days/${day}/sessions`, { sport, minutes });
}

export async function deleteSession(id: number) {
	await send('DELETE', `/training/sessions/${id}`);
}

export async function getSleep(): Promise<Sleep> {
	return (await send('GET', '/sleep')).json();
}

export async function saveNight(day: string, rest: Rest) {
	await send('PUT', `/sleep/nights/${day}`, rest);
}

export async function deleteNight(day: string) {
	await send('DELETE', `/sleep/nights/${day}`);
}

export async function saveSleepMinimum(minutes: number) {
	await send('PUT', '/sleep/minimum', { minutes });
}

export async function getReport(day: string): Promise<Report> {
	return (await send('GET', `/report/${day}`)).json();
}

export async function getPatterns(today: string): Promise<Patterns> {
	return (await send('GET', `/patterns/${today}`)).json();
}

export async function startExample(today: string) {
	await send('POST', '/example', { today });
}

export async function stopExample() {
	await send('DELETE', '/example');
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
