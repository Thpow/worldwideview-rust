# Tornadoes — Tornado Points B

WorldWideView Rust data-source package for `arcgis.fff78125d262.l0`.

ArcGIS FeatureServer layer 'Tornado_Points_B' from 'Tornadoes copy'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays tornadoes in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fff78125d26243ce851daca6b9871e0f
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Tornadoes_1950_2017_1/FeatureServer
- Layer: `Tornado_Points_B` (`esriGeometryPoint`)
- Owner: `djz170030@utdallas.edu_UTDEPPS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
