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
    fixed("Vegetables in season", 25.0, grams)
}

const fn salad() -> Portion {
    fixed("Mixed salad", 18.0, 100.0)
}

const fn oil() -> Portion {
    fixed("Olive oil, 1 tablespoon", 899.0, 10.0)
}

const fn fruit() -> Portion {
    fixed("Fruit in season", 55.0, 150.0)
}

const fn bread(grams: f64) -> Portion {
    scaled("Wholemeal bread", 240.0, grams)
}

const fn pasta(grams: f64) -> Portion {
    scaled("Pasta, dry", 360.0, grams)
}

const fn milk() -> Portion {
    fixed("Semi-skimmed milk", 47.0, 200.0)
}

const fn parmesan(grams: f64) -> Portion {
    scaled("Parmigiano Reggiano", 400.0, grams)
}

const fn passata() -> Portion {
    fixed("Tomato passata", 32.0, 150.0)
}

type Dish = (&'static str, &'static [Portion]);

const OATS: Dish = (
    "Oats with milk and fruit",
    &[scaled("Rolled oats", 375.0, 45.0), milk(), fruit()],
);
const YOGURT: Dish = (
    "Greek yogurt with bread and jam",
    &[
        fixed("Greek yogurt, 2% fat", 73.0, 170.0),
        bread(50.0),
        fixed("Jam", 250.0, 20.0),
    ],
);
const RUSKS: Dish = (
    "Milk and rusks with jam",
    &[
        milk(),
        scaled("Wholemeal rusks (fette biscottate)", 390.0, 40.0),
        fixed("Jam", 250.0, 20.0),
    ],
);
const FRUIT: Dish = ("Fruit", &[fruit()]);
const NUTS: Dish = (
    "Walnuts or almonds",
    &[scaled("Walnuts or almonds", 610.0, 20.0)],
);
const PLAIN_YOGURT: Dish = (
    "Plain yogurt",
    &[fixed("Plain low-fat yogurt", 55.0, 125.0)],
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
            "Pasta with lentils",
            &[
                pasta(65.0),
                scaled("Tinned lentils", 90.0, 130.0),
                vegetables(150.0),
                oil(),
            ],
        ),
        PLAIN_YOGURT,
        (
            "Grilled chicken with vegetables",
            &[
                scaled("Chicken breast", 110.0, 160.0),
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
            "Rice salad with tuna",
            &[
                scaled("Rice, dry", 355.0, 70.0),
                scaled("Tuna in water", 110.0, 100.0),
                vegetables(150.0),
                oil(),
            ],
        ),
        NUTS,
        (
            "Omelette with potatoes",
            &[
                fixed("Eggs, 2 medium", 140.0, 110.0),
                scaled("Potatoes", 80.0, 250.0),
                vegetables(200.0),
                oil(),
            ],
        ),
    ],
    [
        RUSKS,
        FRUIT,
        (
            "Pasta with tomato and parmesan",
            &[pasta(80.0), passata(), parmesan(15.0), salad(), oil()],
        ),
        PLAIN_YOGURT,
        (
            "Baked cod with potatoes",
            &[
                scaled("Cod or hake, fresh or frozen", 80.0, 200.0),
                scaled("Potatoes", 80.0, 250.0),
                vegetables(200.0),
                oil(),
            ],
        ),
    ],
    [
        OATS,
        FRUIT,
        (
            "Rice with chickpeas",
            &[
                scaled("Rice, dry", 355.0, 65.0),
                scaled("Tinned chickpeas", 120.0, 120.0),
                vegetables(150.0),
                oil(),
            ],
        ),
        NUTS,
        (
            "Turkey with vegetables",
            &[
                scaled("Turkey breast", 110.0, 160.0),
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
            "Bresaola and parmesan sandwich",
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
            "Salmon with vegetables",
            &[
                scaled("Salmon, fresh or frozen", 200.0, 130.0),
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
            "Minestrone with beans and pasta",
            &[
                fixed("Minestrone vegetables, fresh or frozen", 35.0, 300.0),
                scaled("Tinned borlotti beans", 95.0, 130.0),
                pasta(40.0),
                parmesan(10.0),
                oil(),
            ],
        ),
        PLAIN_YOGURT,
        (
            "Pizza margherita with salad",
            &[scaled("Pizza margherita", 270.0, 240.0), salad()],
        ),
    ],
    [
        OATS,
        FRUIT,
        (
            "Pasta with meat sauce",
            &[
                pasta(75.0),
                scaled("Lean minced beef", 140.0, 80.0),
                passata(),
                parmesan(10.0),
                oil(),
            ],
        ),
        NUTS,
        (
            "Mozzarella with vegetables",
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
