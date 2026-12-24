//! Calories of common foods, to look up what was eaten without knowing them.
//!
//! The lists are part of the program, so a search needs neither the internet nor the SD card.
//! Where they come from and their licences are in `foods/README.md`.

use std::sync::LazyLock;

use axum::{Json, extract::Query};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

const GENERIC: &str = include_str!("../foods/generic.tsv");
/// The most popular first.
const PRODUCTS: &str = include_str!("../foods/products.tsv");
const MAX_RESULTS: usize = 20;
/// Leaves room for products when many generic foods fit, such as for "pasta".
const MAX_GENERIC: usize = 10;

static FOODS: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let generic = GENERIC.lines().map(|line| parse(line, true));
    let products = PRODUCTS.lines().map(|line| parse(line, false));
    generic.chain(products).collect()
});

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(search_foods))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum Unit {
    G,
    Ml,
}

#[derive(Clone, Copy, Debug, Serialize, ToSchema)]
struct Food {
    name: &'static str,
    /// Missing for foods without a brand, and when the name already says it.
    brand: Option<&'static str>,
    /// Calories in 100 g, or in 100 ml if that is the unit.
    kcal_per_100: u16,
    unit: Unit,
}

struct Entry {
    food: Food,
    /// The words of the name, then those of the brand and of other names.
    words: Vec<String>,
    name_words: usize,
    is_generic: bool,
}

fn parse(line: &'static str, is_generic: bool) -> Entry {
    let mut fields = line.split('\t');
    let mut next = || fields.next().expect("every line has at least four fields");
    let (name, brand, kcal, unit) = (next(), next(), next(), next());
    let other_names = fields.next().unwrap_or_default();
    let mut words = split_words(name);
    let name_words = words.len();
    words.extend(split_words(brand));
    words.extend(split_words(other_names));
    let food = Food {
        name,
        brand: (!brand.is_empty()).then_some(brand),
        kcal_per_100: kcal.parse().expect("calories are a whole number"),
        unit: if unit == "ml" { Unit::Ml } else { Unit::G },
    };
    Entry {
        food,
        words,
        name_words,
        is_generic,
    }
}

/// Lower case and without accents, because phones make them slow to type.
fn split_words(text: &str) -> Vec<String> {
    let plain: String = text
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' | 'ē' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect();
    plain
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(Into::into)
        .collect()
}

/// The part that singular and plural share, such as `mel` for mela and mele. Missing if it is too
/// short to tell words apart.
fn stem(word: &str) -> Option<&str> {
    let stem = word.trim_end_matches(['a', 'e', 'i', 'o']);
    // Also joins pesca and pesche.
    let stem = stem
        .strip_suffix('h')
        .filter(|s| s.ends_with(['c', 'g']))
        .unwrap_or(stem);
    (stem.len() >= 3).then_some(stem)
}

fn is_same_word(a: &str, b: &str) -> bool {
    a == b || (stem(a).is_some() && stem(a) == stem(b))
}

/// How well the name fits. Better ones come first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    Whole,
    /// The query is the start of the name, in whole words.
    Words,
    /// The same, with words that go on.
    Start,
    /// The words are elsewhere in the name, or in the brand.
    Anywhere,
    /// Only without the spaces, such as "cocacola" for Coca-Cola.
    Joined,
}

/// Whether the words start with this text when they are written without spaces.
fn starts_joined(words: &[String], text: &str) -> bool {
    if text.len() < 4 {
        return false;
    }
    let mut rest = text;
    for word in words {
        if rest.len() <= word.len() {
            return word.starts_with(rest);
        }
        match rest.strip_prefix(word.as_str()) {
            Some(after) => rest = after,
            None => return false,
        }
    }
    rest.is_empty()
}

fn fit(entry: &Entry, query: &[String]) -> Option<Fit> {
    let starts_like = |word: &String, q: &String| word.starts_with(q) || is_same_word(word, q);
    if !query
        .iter()
        .all(|q| entry.words.iter().any(|word| starts_like(word, q)))
    {
        return starts_joined(&entry.words, &query.concat()).then_some(Fit::Joined);
    }
    let name = &entry.words[..entry.name_words];
    let mut pairs = name.iter().zip(query);
    Some(if name.len() < query.len() {
        Fit::Anywhere
    } else if pairs.clone().all(|(word, q)| is_same_word(word, q)) {
        if name.len() == query.len() {
            Fit::Whole
        } else {
            Fit::Words
        }
    } else if pairs.all(|(word, q)| starts_like(word, q)) {
        Fit::Start
    } else {
        Fit::Anywhere
    })
}

fn search(foods: &[Entry], query: &str) -> Vec<Food> {
    let query = split_words(query);
    if query.concat().chars().count() < 2 {
        return Vec::new();
    }
    let mut found: Vec<_> = foods
        .iter()
        .filter_map(|entry| {
            let fit = fit(entry, &query)?;
            // Someone who types "mela" means an apple, not a juice that is called the same. Among
            // generic foods the plainest is the most usual. Products are sorted already.
            let rank = match entry.is_generic {
                true if fit <= Fit::Words => (Fit::Whole, 0, entry.name_words),
                true => (fit, 0, entry.name_words),
                false => (fit, 1, 0),
            };
            Some((rank, entry))
        })
        .collect();
    // Keeps the order of the lists where the rank is the same.
    found.sort_by_key(|(rank, _)| *rank);
    let mut generic = 0;
    found
        .into_iter()
        .filter(|(_, entry)| {
            generic += usize::from(entry.is_generic);
            !entry.is_generic || generic <= MAX_GENERIC
        })
        .map(|(_, entry)| entry.food)
        .take(MAX_RESULTS)
        .collect()
}

#[derive(Deserialize, IntoParams)]
struct FoodSearch {
    /// The start of one or more words of a name or brand, from two letters on.
    q: String,
}

/// Search common foods and products sold in Italy, best match first.
#[utoipa::path(
    get,
    path = "/foods",
    params(FoodSearch),
    responses((status = 200, body = Vec<Food>))
)]
async fn search_foods(Query(FoodSearch { q }): Query<FoodSearch>) -> Json<Vec<Food>> {
    Json(search(&FOODS, &q))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<&'static str> {
        let generic = [
            "Mela, secca\t\t250\tg",
            "Mela\t\t55\tg",
            "Caffè\t\t2\tml",
            "Pesche sciroppate\t\t70\tg",
        ];
        let products = ["Mela\tBio\t39\tml", "Succo di mela\tMelinda\t45\tml"];
        let generic = generic.map(|line| parse(line, true));
        let products = products.map(|line| parse(line, false));
        let foods: Vec<_> = generic.into_iter().chain(products).collect();
        search(&foods, query).iter().map(|f| f.name).collect()
    }

    #[test]
    fn the_plainest_food_comes_first() {
        let all = ["Mela", "Mela, secca", "Mela", "Succo di mela"];
        assert_eq!(names("mela"), all);
        assert_eq!(names("succo mela"), ["Succo di mela"]);
        assert_eq!(names("melinda"), ["Succo di mela"]);
    }

    #[test]
    fn accents_and_plurals_do_not_matter() {
        assert_eq!(names("caffe"), ["Caffè"]);
        assert_eq!(names("CAFFÈ"), ["Caffè"]);
        assert_eq!(names("mele")[0], "Mela");
        assert_eq!(names("pesca"), ["Pesche sciroppate"]);
    }

    #[test]
    fn spaces_do_not_matter() {
        assert_eq!(names("succodimela"), ["Succo di mela"]);
        assert_eq!(names("succodi"), ["Succo di mela"]);
        assert_eq!(names("melabio"), ["Mela"]);
        assert!(names("melabiologica").is_empty());
        assert!(names("succodipera").is_empty());
    }

    #[test]
    fn every_line_can_be_read() {
        assert!(FOODS.len() > 20_000);
        assert!(FOODS.iter().all(|e| e.food.kcal_per_100 <= 900));
        // With the amount, name and brand have to fit in the name of an extra.
        for Entry { food, .. } in FOODS.iter() {
            let label = format!("{} {}", food.name, food.brand.unwrap_or_default());
            assert!(label.trim_end().chars().count() <= 86, "{label}");
        }
    }
}
