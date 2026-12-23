//! The week everyone starts with: ordinary Italian meals, with legumes and fish several times and red
//! meat once. Portions grow and shrink with the energy target.

use crate::diet::{Item, Meal, PlannedMeal};

/// Energy in kcal per 100 g, as sold: pasta, rice and oats dry, meat and fish raw, tins drained.
struct Food {
    name: &'static str,
    kcal: f64,
}

struct Portion {
    food: Food,
    grams: f64,
    /// Fruit, vegetables, oil, eggs, milk and yogurt stay the same for everyone.
    scales: bool,
}

const fn fixed(name: &'static str, kcal: f64, grams: f64) -> Portion {
    Portion {
        food: Food { name, kcal },
        grams,
        scales: false,
    }
}

const fn scaled(name: &'static str, kcal: f64, grams: f64) -> Portion {
    Portion {
        food: Food { name, kcal },
        grams,
        scales: true,
    }
}

const fn vegetables(grams: f64) -> Portion {
    fixed("Verdura di stagione", 25.0, grams)
}

const fn salad() -> Portion {
    fixed("Insalata mista", 18.0, 100.0)
}

const fn oil() -> Portion {
    fixed("Olio d'oliva, 1 cucchiaio", 899.0, 10.0)
}

const fn fruit() -> Portion {
    fixed("Frutta di stagione", 55.0, 150.0)
}

const fn bread(grams: f64) -> Portion {
    scaled("Pane integrale", 240.0, grams)
}

const fn pasta(grams: f64) -> Portion {
    scaled("Pasta secca", 360.0, grams)
}

const fn milk() -> Portion {
    fixed("Latte parzialmente scremato", 47.0, 200.0)
}

const fn parmesan(grams: f64) -> Portion {
    scaled("Parmigiano Reggiano", 400.0, grams)
}

const fn passata() -> Portion {
    fixed("Passata di pomodoro", 32.0, 150.0)
}

type Dish = (&'static str, &'static [Portion]);

const OATS: Dish = (
    "Avena con latte e frutta",
    &[scaled("Fiocchi d'avena", 375.0, 45.0), milk(), fruit()],
);
const YOGURT: Dish = (
    "Yogurt greco con pane e marmellata",
    &[
        fixed("Yogurt greco 2% di grassi", 73.0, 170.0),
        bread(50.0),
        fixed("Marmellata", 250.0, 20.0),
    ],
);
const RUSKS: Dish = (
    "Latte e fette biscottate con marmellata",
    &[
        milk(),
        scaled("Fette biscottate integrali", 390.0, 40.0),
        fixed("Marmellata", 250.0, 20.0),
    ],
);
const FRUIT: Dish = ("Frutta", &[fruit()]);
const NUTS: Dish = ("Noci o mandorle", &[scaled("Noci o mandorle", 610.0, 20.0)]);
const PLAIN_YOGURT: Dish = (
    "Yogurt bianco",
    &[fixed("Yogurt bianco magro", 55.0, 125.0)],
);

const MEALS: [Meal; 5] = [
    Meal::Breakfast,
    Meal::MorningSnack,
    Meal::Lunch,
    Meal::AfternoonSnack,
    Meal::Dinner,
];

/// Monday first, with one dish for each of the meals.
const WEEK: [[Dish; 5]; 7] = [
    [
        OATS,
        FRUIT,
        (
            "Pasta e lenticchie",
            &[
                pasta(65.0),
                scaled("Lenticchie in scatola", 90.0, 130.0),
                vegetables(150.0),
                oil(),
            ],
        ),
        PLAIN_YOGURT,
        (
            "Pollo alla griglia con verdure",
            &[
                scaled("Petto di pollo", 110.0, 160.0),
                vegetables(200.0),
                bread(70.0),
                oil(),
            ],
        ),
    ],
    [
        YOGURT,
        FRUIT,
        (
            "Insalata di riso con tonno",
            &[
                scaled("Riso", 355.0, 70.0),
                scaled("Tonno al naturale", 110.0, 100.0),
                vegetables(150.0),
                oil(),
            ],
        ),
        NUTS,
        (
            "Frittata con patate",
            &[
                fixed("Uova, 2 medie", 140.0, 110.0),
                scaled("Patate", 80.0, 250.0),
                vegetables(200.0),
                oil(),
            ],
        ),
    ],
    [
        RUSKS,
        FRUIT,
        (
            "Pasta al pomodoro con parmigiano",
            &[pasta(80.0), passata(), parmesan(15.0), salad(), oil()],
        ),
        PLAIN_YOGURT,
        (
            "Merluzzo al forno con patate",
            &[
                scaled("Merluzzo o nasello, fresco o surgelato", 80.0, 200.0),
                scaled("Patate", 80.0, 250.0),
                vegetables(200.0),
                oil(),
            ],
        ),
    ],
    [
        OATS,
        FRUIT,
        (
            "Riso e ceci",
            &[
                scaled("Riso", 355.0, 65.0),
                scaled("Ceci in scatola", 120.0, 120.0),
                vegetables(150.0),
                oil(),
            ],
        ),
        NUTS,
        (
            "Tacchino con verdure",
            &[
                scaled("Fesa di tacchino", 110.0, 160.0),
                vegetables(200.0),
                bread(70.0),
                oil(),
            ],
        ),
    ],
    [
        YOGURT,
        FRUIT,
        (
            "Panino con bresaola e parmigiano",
            &[
                bread(90.0),
                scaled("Bresaola", 150.0, 60.0),
                parmesan(15.0),
                salad(),
                oil(),
            ],
        ),
        PLAIN_YOGURT,
        (
            "Salmone con verdure",
            &[
                scaled("Salmone, fresco o surgelato", 200.0, 130.0),
                vegetables(200.0),
                bread(60.0),
                oil(),
            ],
        ),
    ],
    [
        RUSKS,
        FRUIT,
        (
            "Minestrone con fagioli e pasta",
            &[
                fixed("Verdure per minestrone, fresche o surgelate", 35.0, 300.0),
                scaled("Fagioli borlotti in scatola", 95.0, 130.0),
                pasta(40.0),
                parmesan(10.0),
                oil(),
            ],
        ),
        PLAIN_YOGURT,
        (
            "Pizza margherita con insalata",
            &[scaled("Pizza margherita", 270.0, 240.0), salad()],
        ),
    ],
    [
        OATS,
        FRUIT,
        (
            "Pasta al ragù",
            &[
                pasta(75.0),
                scaled("Macinato magro di manzo", 140.0, 80.0),
                passata(),
                parmesan(10.0),
                oil(),
            ],
        ),
        NUTS,
        (
            "Mozzarella con verdure",
            &[
                scaled("Mozzarella", 253.0, 100.0),
                vegetables(250.0),
                bread(60.0),
            ],
        ),
    ],
];

pub fn week(target_kcal: i64) -> Vec<Vec<PlannedMeal>> {
    WEEK.iter()
        .map(|dishes| day(dishes, target_kcal as f64))
        .collect()
}

fn day(dishes: &[Dish; 5], target_kcal: f64) -> Vec<PlannedMeal> {
    let energy = |scales| -> f64 {
        let portions = dishes.iter().flat_map(|(_, portions)| *portions);
        portions
            .filter(|p| p.scales == scales)
            .map(|p| p.food.kcal * p.grams / 100.0)
            .sum()
    };
    let factor = (target_kcal - energy(false)) / energy(true);
    MEALS
        .into_iter()
        .zip(dishes)
        .map(|(meal, (name, portions))| PlannedMeal {
            meal,
            name: (*name).into(),
            items: portions.iter().map(|p| item(p, factor)).collect(),
        })
        .collect()
}

fn item(portion: &Portion, factor: f64) -> Item {
    let grams = if portion.scales {
        // Nobody weighs food more exactly than this.
        ((portion.grams * factor / 5.0).round() * 5.0).max(5.0)
    } else {
        portion.grams
    };
    Item {
        food: portion.food.name.into(),
        amount: format!("{grams} g"),
        kcal: (portion.food.kcal * grams / 100.0).round() as i64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_day_meets_the_target() {
        for target in (900..=3600).step_by(100) {
            for (index, meals) in week(target).iter().enumerate() {
                let total: i64 = meals.iter().map(PlannedMeal::kcal).sum();
                let difference = (total - target).abs();
                assert!(difference <= 50, "day {index}: {total} for {target}");
            }
        }
    }
}
