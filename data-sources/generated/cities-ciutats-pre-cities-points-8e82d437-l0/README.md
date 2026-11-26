# Cities Ciutats — PRE cities points

WorldWideView Rust data-source package for `arcgis.8e82d437dc87.l0`.

ArcGIS FeatureServer layer 'PRE_cities_points' from 'CITIES_Ciutats'. Ciutats de smou. Es carreguen via cron.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e82d437dc87457fa71bff288e2be7fa
- Service: https://services-eu1.arcgis.com/EqeJa4qarrKQeBKb/arcgis/rest/services/CITIES_Ciutats/FeatureServer
- Layer: `PRE_cities_points` (`esriGeometryPoint`)
- Owner: `SMOUBSM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
