import type { MealKind } from '#lib/api.ts';

const LOCALE = 'en-GB';
const DAY_MS = 24 * 60 * 60 * 1000;

export const MEAL_NAMES: Record<MealKind, string> = {
	breakfast: 'Breakfast',
	morning_snack: 'Morning snack',
	lunch: 'Lunch',
	afternoon_snack: 'Afternoon snack',
	dinner: 'Dinner'
};

/** Days since 1970, for a day written as 2026-12-31. */
export function dayNumber(day: string): number {
	return Date.parse(`${day}T00:00:00Z`) / DAY_MS;
}

export function addDays(day: string, days: number): string {
	return new Date((dayNumber(day) + days) * DAY_MS).toISOString().slice(0, 10);
}

export function today(): string {
	const now = new Date();
	return new Date(now.getTime() - now.getTimezoneOffset() * 60_000).toISOString().slice(0, 10);
}

export function formatDay(day: string | number, options: Intl.DateTimeFormatOptions): string {
	const time = (typeof day === 'string' ? dayNumber(day) : day) * DAY_MS;
	return new Date(time).toLocaleDateString(LOCALE, { ...options, timeZone: 'UTC' });
}

export const formatDate = (day: string | number) => formatDay(day, { dateStyle: 'medium' });

export const formatKg = (kg: number) =>
	kg.toLocaleString(LOCALE, { minimumFractionDigits: 1, maximumFractionDigits: 1 });

export const formatKcal = (kcal: number) => `${Math.round(kcal).toLocaleString(LOCALE)} kcal`;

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
