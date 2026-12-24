import type { Body, Day, MealKind, MealStatus, Sport } from '#lib/api.ts';

const LOCALE = 'it-IT';
const DAY_MS = 24 * 60 * 60 * 1000;

export const MEAL_NAMES: Record<MealKind, string> = {
	breakfast: 'Colazione',
	morning_snack: 'Spuntino',
	lunch: 'Pranzo',
	afternoon_snack: 'Merenda',
	dinner: 'Cena'
};

export const SPORT_NAMES: Record<Sport, string> = {
	walking: 'Camminata',
	cycling: 'Bici',
	home: 'Esercizi a casa',
	running: 'Corsa',
	swimming: 'Nuoto',
	other: 'Altro'
};

/** How active a normal day is, from the least to the most. */
export const ACTIVITY_NAMES: Record<Body['activity'], string> = {
	low: 'Quasi sempre a sedere',
	light: "Un po' di cammino o esercizio leggero",
	moderate: 'In piedi, o esercizio quasi ogni giorno'
};

export const WEEKDAYS = [
	'Lunedì',
	'Martedì',
	'Mercoledì',
	'Giovedì',
	'Venerdì',
	'Sabato',
	'Domenica'
];

const FEMININE_MEALS: MealKind[] = ['breakfast', 'afternoon_snack', 'dinner'];

/** Says that a meal was eaten or skipped, in the gender of its name. */
export function formatStatus(meal: MealKind, status: MealStatus): string {
	const ending = FEMININE_MEALS.includes(meal) ? 'a' : 'o';
	return (status === 'eaten' ? 'mangiat' : 'saltat') + ending;
}

/** Days since 1970, for a day written as 2026-12-31. */
export function dayNumber(day: string): number {
	return Date.parse(`${day}T00:00:00Z`) / DAY_MS;
}

export function addDays(day: string, days: number): string {
	return new Date((dayNumber(day) + days) * DAY_MS).toISOString().slice(0, 10);
}

/** Monday is 0. The first day of 1970 was a Thursday. */
export const weekdayIndex = (day: string) => (dayNumber(day) + 3) % 7;

export function today(): string {
	const now = new Date();
	return new Date(now.getTime() - now.getTimezoneOffset() * 60_000).toISOString().slice(0, 10);
}

export function formatDay(day: string | number, options: Intl.DateTimeFormatOptions): string {
	const time = (typeof day === 'string' ? dayNumber(day) : day) * DAY_MS;
	return new Date(time).toLocaleDateString(LOCALE, { ...options, timeZone: 'UTC' });
}

export const formatDate = (day: string | number) => formatDay(day, { dateStyle: 'medium' });

const capitalise = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** Oggi, Ieri or the weekday. */
export const formatDayName = (day: string) =>
	day === today()
		? 'Oggi'
		: day === addDays(today(), -1)
			? 'Ieri'
			: capitalise(formatDay(day, { weekday: 'long' }));

/** Splits days in order into months, each with its name. */
export function byMonth<T extends { day: string }>(entries: T[]): { name: string; entries: T[] }[] {
	return [...Map.groupBy(entries, ({ day }) => day.slice(0, 7)).values()].map((entries) => ({
		name: formatDay(entries[0]!.day, { month: 'long', year: 'numeric' }),
		entries
	}));
}

export const formatTime = (time: string) =>
	new Date(time).toLocaleString(LOCALE, { dateStyle: 'medium', timeStyle: 'short' });

/** With one decimal at most. */
export const formatNumber = (value: number) =>
	value.toLocaleString(LOCALE, { maximumFractionDigits: 1 });

export const formatKg = (kg: number) =>
	kg.toLocaleString(LOCALE, { minimumFractionDigits: 1, maximumFractionDigits: 1 });

export const formatKcal = (kcal: number) => `${formatNumber(Math.round(kcal))} kcal`;

/** Portions are rounded, so eating exactly the plan can end slightly above the target. */
const ROUNDING_KCAL = 50;

/** The calories left on a day as a number and the words after it, or those eaten without a plan. */
export function formatLeft({ target_kcal, eaten_kcal }: Day): [string, string] {
	const left = target_kcal === null ? null : target_kcal - eaten_kcal;
	if (left === null) return [formatNumber(eaten_kcal), 'kcal mangiate'];
	if (left < 0 && left >= -ROUNDING_KCAL) return [formatNumber(eaten_kcal), 'kcal, come da piano'];
	return [formatNumber(Math.abs(left)), left >= 0 ? 'kcal rimaste' : 'kcal in più'];
}

/** From 1 to 5. */
export const SLEEP_QUALITIES = ['Pessimo', 'Scarso', 'Medio', 'Buono', 'Ottimo'];

/** Hours and minutes, such as 7 h 30 min. */
export function formatDuration(minutes: number): string {
	const whole = Math.round(minutes);
	const rest = whole % 60;
	const hours = `${Math.floor(whole / 60)} h`;
	return rest ? `${hours} ${rest} min` : hours;
}

export const formatRest = ({ minutes, quality }: { minutes: number; quality: number }) =>
	`${formatDuration(minutes)}, ${SLEEP_QUALITIES[quality - 1]?.toLowerCase()}`;

/** How long an activity took and roughly what it used, if known. */
export const formatEffort = (minutes: number, kcal: number | null) =>
	`${minutes} min${kcal === null ? '' : `, circa ${formatKcal(kcal)}`}`;

/** A change with its sign, using a real minus and no sign for zero. */
export const formatChange = (kg: number) =>
	`${kg >= 0.05 ? '+' : kg <= -0.05 ? '−' : ''}${formatKg(Math.abs(kg))}`;

/** Reads a whole number, which may have separators between thousands as in 1,200 or 1.200. */
export function parseWholeNumber(text: string): number | null {
	const trimmed = text.trim();
	return /^(\d+|\d{1,3}([.,\s]\d{3})+)$/.test(trimmed) ? Number(trimmed.replace(/\D/g, '')) : null;
}

/** Reads a number typed with a decimal point or, as on Italian keyboards, a comma. */
export function parseNumber(text: string): number | null {
	const normalised = text.trim().replace(',', '.');
	return /^\d+(\.\d+)?$/.test(normalised) ? Number(normalised) : null;
}

/** Reads hours, which may have decimals, and minutes, which may be empty. */
export function parseDuration(hours: string, minutes: string): number | null {
	const h = parseNumber(hours);
	const m = minutes.trim() === '' ? 0 : parseWholeNumber(minutes);
	return h === null || m === null || m > 59 ? null : Math.round(h * 60) + m;
}
