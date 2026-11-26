# Airports: Airports

WorldWideView Rust data-source package for `arcgis.2a2904fa6395.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Airports'. Airports with COVID-19 TCP data 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a2904fa6395455898cae86d9a18accf
- Service: https://services5.arcgis.com/WO0dQcVbxj7TZHkH/arcgis/rest/services/Airports/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `GeoOps_DPSNB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
