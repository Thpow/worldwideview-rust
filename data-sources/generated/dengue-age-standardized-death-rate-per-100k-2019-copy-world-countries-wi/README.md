# Dengue - Age Standardized Death Rate Per 100K (2019) — World Countries with Age Standardized

WorldWideView Rust data-source package for `arcgis.3cae06ecc1c9.l0`.

ArcGIS FeatureServer layer 'World_Countries_with_Age_Standardized_Death_Rates_for_Neglected_Tropical_Diseases_2019' from 'Dengue - Age Standardized Death Rate Per 100K (2019) - copy'. Created by downloading data from World Health Organization Global Health Observatory on age standardized death rates for neglected tropical diseases in 2019 and then joining to world countries using the ISO3 code. https://www.who.int/data/gho/data/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3cae06ecc1c94d06be2847f3471699f5
- Service: https://services2.arcgis.com/xsh7pVZv42relbEf/arcgis/rest/services/World_Countries_with_Age_Standardized_Death_Rates_for_Neglected_Tropical_Diseases_2019/FeatureServer
- Layer: `World_Countries_with_Age_Standardized_Death_Rates_for_Neglected_Tropical_Diseases_2019` (`esriGeometryPolygon`)
- Owner: `BucknellGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
