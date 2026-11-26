# Tennessee River Mile Markers — rivermiles

WorldWideView Rust data-source package for `arcgis.bb57965ba8eb.l0`.

ArcGIS FeatureServer layer 'rivermiles' from 'Tennessee River Mile Markers'. This service provides detailed river mile markers along Tennessee rivers to assist navigation and regional planning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb57965ba8eb40bf8766436549071a1e
- Service: https://services3.arcgis.com/PWXNAH2YKmZY7lBq/arcgis/rest/services/RiverMiles/FeatureServer
- Layer: `rivermiles` (`esriGeometryPoint`)
- Owner: `TWRA_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
