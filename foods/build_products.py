"""Makes products.tsv from the Open Food Facts database.

Download food.parquet (8 GB) from
https://huggingface.co/datasets/openfoodfacts/product-database, then run:

    pip install pyarrow
    python build_products.py food.parquet
"""

import html
import re
import sys
import unicodedata
from multiprocessing import Pool
from pathlib import Path

import pyarrow.parquet as pq

# Fewer people than this looked at a product: it is rare, and its data is seldom checked.
MIN_SCANS = 2
MAX_NAME_LENGTH = 60
MAX_BRAND_LENGTH = 25
COLUMNS = [
    "product_name",
    "brands",
    "product_quantity_unit",
    "unique_scans_n",
    "categories_tags",
    "obsolete",
]
NUTRIENTS = ["nutriments.list.element.name", "nutriments.list.element.100g"]
SIZE = re.compile(
    r"[\s,(-]*\b(\d+\s*x\s*)?\d+([.,]\d+)?\s*(g|gr|kg|ml|cl|l|lt)\b[.)]*\s*$", re.IGNORECASE
)


def read_groups(task):
    path, groups = task
    file = pq.ParquetFile(path)
    found = []
    for group in groups:
        first = file.read_row_group(group, columns=["countries_tags", "unique_scans_n"])
        rows = [
            i
            for i, row in enumerate(first.to_pylist())
            if "en:italy" in (row["countries_tags"] or [])
            and (row["unique_scans_n"] or 0) >= MIN_SCANS
        ]
        if not rows:
            continue
        products = file.read_row_group(group, columns=COLUMNS).take(rows).to_pylist()
        nutrients = file.read_row_group(group, columns=NUTRIENTS).take(rows).to_pylist()
        for product, row in zip(products, nutrients):
            product["per_100"] = {n["name"]: n["100g"] for n in row["nutriments"] or []}
            found.append(product)
    return found


COMPANY = re.compile(
    r"\s+(technical services?|services?|commerciale|s\.?p\.?a|s\.?r\.?l|sa/nv|nv|gmbh)\b.*", re.IGNORECASE
)


def words(text):
    plain = unicodedata.normalize("NFKD", text.lower())
    plain = "".join(c for c in plain if not unicodedata.combining(c))
    return re.findall(r"[a-z0-9]+", plain)


def clean(text):
    text = " ".join(html.unescape(html.unescape(text or "")).split()).strip(" -,.;:*")
    if text.isupper() and len(text) > 4:
        text = text.capitalize()
    return text[:1].upper() + text[1:]


def name_of(product):
    names = {n["lang"]: n["text"] for n in product["product_name"] or []}
    return clean(SIZE.sub("", clean(names.get("it") or names.get("main"))))


def kcal_of(product):
    """Missing when the calories do not fit the other nutrients, which means a typing error."""
    per_100 = product["per_100"]
    kcal = per_100.get("energy-kcal")
    main = [per_100.get(n) for n in ("fat", "carbohydrates", "proteins")]
    if kcal is None or None in main or not 0 <= kcal <= 900 or sum(main) > 105:
        return None
    fat, carbohydrates, proteins = main
    fibre, alcohol = (per_100.get(n) or 0 for n in ("fiber", "alcohol"))
    expected = 9 * fat + 4 * carbohydrates + 4 * proteins + 2 * fibre + 5.5 * alcohol
    return round(kcal) if abs(expected - kcal) <= max(10, 0.15 * kcal) else None


def unit_of(product):
    categories = product["categories_tags"] or []
    in_ml = product["product_quantity_unit"] == "ml"
    if any("ice-cream" in c or "frozen-dessert" in c for c in categories):
        # Their labels mix up values for 100 g and 100 ml, which differ by half.
        return None if in_ml else "g"
    return "ml" if in_ml or "en:beverages" in categories else "g"


def main():
    path = sys.argv[1]
    count = pq.ParquetFile(path).metadata.num_row_groups
    tasks = [(path, range(i, min(i + 40, count))) for i in range(0, count, 40)]
    with Pool() as pool:
        products = [p for found in pool.imap(read_groups, tasks) for p in found]
    products.sort(key=lambda p: (-p["unique_scans_n"], name_of(p)))

    kept = {}
    lines = []
    for product in products:
        name, kcal, unit = name_of(product), kcal_of(product), unit_of(product)
        if product["obsolete"] or kcal is None or unit is None:
            continue
        if not 2 < len(name) <= MAX_NAME_LENGTH or not re.search("[a-zA-Z]{3}", name):
            continue
        # The same product is often there once per package size or country.
        brands = set(words(product["brands"] or ""))
        key = sorted(set(words(name)) - brands) or sorted(set(words(name)))
        same_name = kept.setdefault("".join(key), [])
        no_brand = brands <= set(words(name))
        if same_name and (no_brand or any(brands & other for other in same_name)):
            continue
        same_name.append(brands)
        brand = COMPANY.sub("", clean((product["brands"] or "").split(",")[0]))[:MAX_BRAND_LENGTH].strip()
        if set(words(brand)) <= set(words(name)):
            brand = ""
        lines.append(f"{name}\t{brand}\t{kcal}\t{unit}\n")
    Path(__file__).with_name("products.tsv").write_text("".join(lines), encoding="utf-8")
    print(f"{len(lines)} products")


if __name__ == "__main__":
    main()
