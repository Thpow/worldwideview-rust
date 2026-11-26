# Landmarks

WorldWideView Rust data-source package for `arcgis.ed18d4a39dbf.l0`.

ArcGIS FeatureServer layer 'Landmarks' from 'Landmarks'. Landmarks and key park areas in Morris County Park Commission facilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed18d4a39dbf4e42ad7ccf9854473bf2
- Service: https://services7.arcgis.com/ngZb61RR93O6yBO4/arcgis/rest/services/Landmarks/FeatureServer
- Layer: `Landmarks` (`esriGeometryPoint`)
- Owner: `MCPCAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
