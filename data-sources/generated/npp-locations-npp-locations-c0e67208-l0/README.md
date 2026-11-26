# NPP Locations

WorldWideView Rust data-source package for `arcgis.c0e672081ae3.l0`.

ArcGIS FeatureServer layer 'NPP_Locations' from 'NPP Locations'. Locations of Nuclear Power Plants in Illinois

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0e672081ae34692a496d6bc5a4efa59
- Service: https://services2.arcgis.com/QUAsjBqieHEMNnZW/arcgis/rest/services/NPP_Locations/FeatureServer
- Layer: `NPP_Locations` (`esriGeometryPoint`)
- Owner: `Talon.Holmes_ilema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
