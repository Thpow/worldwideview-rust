# 311 Incidents GKalter

WorldWideView Rust data-source package for `arcgis.a0a16add19ca.l0`.

ArcGIS FeatureServer layer '311_Incidents_GKalter' from '311_Incidents_GKalter'. The following layer showcases and classifies 311 non emergency calls and gives their accompanying location.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0a16add19ca492987cf980a093b9a8a
- Service: https://services5.arcgis.com/FKwcDz27wRAj4HUT/arcgis/rest/services/311_Incidents_GKalter/FeatureServer
- Layer: `311_Incidents_GKalter` (`esriGeometryPoint`)
- Owner: `GKalter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
