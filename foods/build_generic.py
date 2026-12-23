"""Makes generic.tsv from the Swiss Food Composition Database.

Download the Excel file in Italian from https://naehrwertdaten.ch/it/downloads/, then run:

    pip install openpyxl
    python build_generic.py Banca_dati_svizzera_dei_valori_nutritivi.xlsx
"""

import re
import sys
from pathlib import Path

import openpyxl

SHEET = "Alimenti generici"
# What the notes in brackets say is either expected or too long for a phone.
NOTES = re.compile(
    r"\s*\((senza ag\w+ta|in media|medi[ae]|con sale iodato|sale non iodato)[^)]*\)", re.IGNORECASE
)
# Swiss names that people in Italy would not search for.
RENAMED = {
    "Pommes Chips": "Patatine in busta",
    "Pane bigio": "Pane semi-integrale",
    "Zwieback": None,
}
TYPOS = {"biancho": "bianco", "gasso,": "grasso,", "strapazato": "strapazzato", "natuale": "naturale"}
# With the amount, it has to fit in the name of an extra.
MAX_NAME_LENGTH = 86
SYNONYMS = {
    "Patate fritte": "Patatine fritte",
    "Bombolone farcito": "Krapfen",
    "Cornetto al burro, bianco": "Brioche",
    "Vino spumante": "Prosecco",
    "Uvetta": "Uva passa",
}


def main():
    sheet = openpyxl.load_workbook(sys.argv[1], read_only=True)[SHEET]
    rows = sheet.iter_rows(min_row=3, values_only=True)
    header = next(rows)
    columns = [
        header.index(name)
        for name in ("Nome", "Sinonimi", "Categoria", "Densità", "Energia, kilocalorie (kcal)")
    ]
    seen = set()
    lines = []
    for row in rows:
        name, synonyms, category, density, kcal = (row[column] for column in columns)
        if not name:
            continue
        name = " ".join(NOTES.sub("", name).split()).rstrip(" ,")
        synonyms = " ".join((synonyms or "").replace(";", " ").split())
        for wrong, right in TYPOS.items():
            name = name.replace(wrong, right)
        if name in RENAMED:
            name, synonyms = RENAMED[name] or synonyms, ""
        synonyms += "".join(f" {s}" for start, s in SYNONYMS.items() if name.startswith(start))
        unit = "g"
        if category.startswith("Bevande") and density:
            # The table gives drinks by weight too.
            kcal, unit = kcal * density, "ml"
        if name in seen or len(name) > MAX_NAME_LENGTH:
            continue
        seen.add(name)
        lines.append(f"{name}\t\t{round(kcal)}\t{unit}\t{synonyms.strip()}".rstrip("\t") + "\n")
    Path(__file__).with_name("generic.tsv").write_text("".join(lines), encoding="utf-8")
    print(f"{len(lines)} foods")


if __name__ == "__main__":
    main()
