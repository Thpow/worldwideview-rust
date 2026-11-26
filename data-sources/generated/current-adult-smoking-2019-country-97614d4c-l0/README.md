# % Current Adult Smoking (2019) — Country

WorldWideView Rust data-source package for `arcgis.97614d4c0ff5.l0`.

ArcGIS FeatureServer layer 'Country' from '% Current Adult Smoking (2019)'. This feature layer contains 2022 County Health Rankings data for nation, states, and counties. Includes measures of health factors (e.g., uninsured, child poverty, physical inactivity) & health outcomes (e.g., life expectancy, low birth weight).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=97614d4c0ff54b1985e6c1bdb48d5cdd
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/2022_County_Health_Rankings/FeatureServer
- Layer: `Country` (`esriGeometryPolygon`)
- Owner: `lisa.douangchai_cancer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
