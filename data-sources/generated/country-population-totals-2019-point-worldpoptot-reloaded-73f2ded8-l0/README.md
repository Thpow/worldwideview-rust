# Country Population Totals (2019, point) — worldPopTot reloaded

WorldWideView Rust data-source package for `arcgis.73f2ded86284.l0`.

ArcGIS FeatureServer layer 'worldPopTot_reloaded' from 'Country Population Totals (2019, point)'. United Nations Population Division: derived from male and female life expectancy at birth. Dat range from 1960 to 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73f2ded8628440fdb52c6ff3b1d980c5
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/worldPopTot_reloaded/FeatureServer
- Layer: `worldPopTot_reloaded` (`esriGeometryPoint`)
- Owner: `Esri_GeoInquiry_APHG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
