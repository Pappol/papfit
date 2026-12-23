//! The training weeks to choose from. They start short and easy, cost nothing, and move outside on a bike
//! in the warm half of the year.

use jiff::civil::Date;

use crate::training::{Season, Sport, Workout};

pub const LEVELS: usize = 4;

#[derive(Clone, Copy)]
enum Slot {
    Walk,
    /// Cycling in the warm season, and a walk in the cold one.
    Outing,
    Home,
}

use Slot::{Home, Outing, Walk};

/// Monday first. The jump between two levels is about half an hour to an hour a week.
const WEEKS: [[Option<(Slot, i64)>; 7]; LEVELS] = [
    [
        Some((Walk, 20)),
        None,
        Some((Home, 10)),
        None,
        Some((Walk, 20)),
        None,
        Some((Outing, 25)),
    ],
    [
        Some((Walk, 25)),
        None,
        Some((Home, 15)),
        None,
        Some((Outing, 25)),
        Some((Home, 10)),
        Some((Outing, 30)),
    ],
    [
        Some((Walk, 30)),
        Some((Home, 15)),
        None,
        Some((Outing, 35)),
        Some((Walk, 25)),
        Some((Home, 15)),
        Some((Outing, 40)),
    ],
    [
        Some((Walk, 35)),
        Some((Home, 20)),
        Some((Outing, 40)),
        None,
        Some((Walk, 30)),
        Some((Home, 20)),
        Some((Outing, 50)),
    ],
];

pub fn season(day: Date) -> Season {
    if (4..=9).contains(&day.month()) {
        Season::Warm
    } else {
        Season::Cold
    }
}

/// `level` starts at 1.
pub fn week(level: usize, season: Season) -> Vec<Option<Workout>> {
    WEEKS[level - 1]
        .iter()
        .map(|slot| slot.map(|(slot, minutes)| workout(slot, minutes, level, season)))
        .collect()
}

/// The level whose week is about as long.
pub fn nearest_level(minutes: i64) -> usize {
    (1..=LEVELS)
        .min_by_key(|level| (week_minutes(*level) - minutes).abs())
        .unwrap_or(1)
}

pub fn week_minutes(level: usize) -> i64 {
    WEEKS[level - 1].iter().flatten().map(|slot| slot.1).sum()
}

fn workout(slot: Slot, minutes: i64, level: usize, season: Season) -> Workout {
    let steps = |lines: &[&str]| lines.iter().map(|line| (*line).to_owned()).collect();
    match (slot, season) {
        (Outing, Season::Warm) => Workout {
            sport: Sport::Cycling,
            name: "Giro in bici".into(),
            minutes,
            steps: steps(&[
                "Scegli un percorso piano e con poco traffico.",
                "Pedala con un rapporto leggero, a un ritmo che ti permetta di parlare.",
                "Porta acqua e casco, ed evita le ore più calde.",
            ]),
        },
        (Walk | Outing, _) => Workout {
            sport: Sport::Walking,
            name: "Camminata a passo svelto".into(),
            minutes,
            steps: steps(&[
                "Primi 5 minuti a passo tranquillo.",
                "Poi accelera: devi poter parlare, ma non cantare.",
                "Ultimi 5 minuti di nuovo con calma.",
            ]),
        },
        (Home, _) => {
            let count = 6 + 2 * level;
            let seconds = 10 + 5 * level;
            let mut lines = vec![
                format!("Alzate dalla sedia, {count} volte."),
                format!("Piegamenti contro il muro, {count} volte."),
                format!("Ponte per i glutei a terra, {count} volte."),
                format!("Plank sulle ginocchia, {seconds} secondi."),
            ];
            lines.push(format!(
                "Ripeti il giro per {minutes} minuti, con un minuto di pausa tra un giro e l'altro."
            ));
            Workout {
                sport: Sport::Home,
                name: "Esercizi a casa".into(),
                minutes,
                steps: lines,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;

    use super::*;

    #[test]
    fn every_level_adds_a_little_and_keeps_a_rest_day() {
        assert!(week_minutes(1) <= 90);
        for level in 1..=LEVELS {
            let week = week(level, Season::Warm);
            assert_eq!(week.len(), 7);
            assert!(week.contains(&None));
            if level > 1 {
                let added = week_minutes(level) - week_minutes(level - 1);
                assert!((15..=60).contains(&added), "level {level} adds {added}");
            }
        }
    }

    #[test]
    fn cycling_is_for_the_warm_season() {
        let cycles = |day| {
            let week = week(1, season(day));
            week.iter().flatten().any(|w| w.sport == Sport::Cycling)
        };
        assert!(cycles(date(2026, 6, 1)));
        assert!(!cycles(date(2026, 12, 1)));
    }
}
