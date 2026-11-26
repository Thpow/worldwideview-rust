# AAFIF World Airfields

WorldWideView Rust data-source package for `arcgis.d23f215b4a61.l0`.

ArcGIS FeatureServer layer 'WorldAirfields' from 'AAFIF_WorldAirfields'. AFFIF World Airfields: Airports, Heliports, etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d23f215b4a6145bd85dd289a219ab288
- Service: https://services5.arcgis.com/WkRMRUcLHU61lfME/arcgis/rest/services/AAFIF_WorldAirfields/FeatureServer
- Layer: `WorldAirfields` (`esriGeometryPoint`)
- Owner: `jbauer_esrinstallations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
