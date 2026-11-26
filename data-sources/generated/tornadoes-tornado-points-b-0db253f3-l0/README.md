# Tornadoes — Tornado Points B (Federal User Community)

WorldWideView Rust data-source package for `arcgis.0db253f3e83a.l0`.

ArcGIS FeatureServer layer 'Tornado_Points_B' from 'Tornadoes'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays tornadoes in the United States, Puerto Rico and U.S. Virgin Islands between 1950 and 2025. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0db253f3e83a4c5f9f5ab9577f2dcb49
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Tornadoes_1950_2017_1/FeatureServer
- Layer: `Tornado_Points_B` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
