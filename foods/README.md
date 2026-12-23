# Food data

Calories of foods for the search under "Extra". The lists are built into the server. Both have one food per
line, with tabs between the name, brand, kcal per 100, unit (`g` or `ml`) and, in `generic.tsv`, other names.
These files are not under Papfit's MIT licence.

| File | Contents | Source and licence |
|---|---|---|
| `generic.tsv` | Foods without a brand | [Swiss Food Composition Database](https://naehrwertdaten.ch/it/downloads/) V 7.1, Federal Food Safety and Veterinary Office (FSVO). Free for any use when the source is named. We shortened names, added a few synonyms, and converted drinks to ml. |
| `products.tsv` | Products sold in Italy, most viewed first | [Open Food Facts](https://world.openfoodfacts.org), export of 23 December 2026. Database under the [Open Database License 1.0](https://opendatacommons.org/licenses/odbl/1-0/), contents under the [Database Contents License 1.0](https://opendatacommons.org/licenses/dbcl/1-0/). This selection of it is available under the same licences. |

The app names both sources below the search results. Keep it that way, because their terms require it.

To update a list, follow the instructions at the top of `build_generic.py` or `build_products.py`. Products whose
calories don't fit their other nutrients are left out, because volunteers type them in and make mistakes.
