# World Cities (esri dm)

WorldWideView Rust data-source package for `arcgis.c38377dbfc0f.l0`.

ArcGIS FeatureServer layer 'world_cities' from 'World Cities'. World Cities provides a base map layer of the cities for the world. The cities include national capitals, provincial capitals, major population centers, and landmark cities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c38377dbfc0f4c3dba27f9424e3a7f90
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Cities_analysis/FeatureServer
- Layer: `world_cities` (`esriGeometryPoint`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
