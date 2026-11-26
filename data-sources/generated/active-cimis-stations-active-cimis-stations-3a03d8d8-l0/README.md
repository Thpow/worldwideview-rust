# Active CIMIS Stations

WorldWideView Rust data-source package for `arcgis.3a03d8d81657.l0`.

ArcGIS FeatureServer layer 'Active CIMIS Stations' from 'Active CIMIS Stations'. Feature layer showing active CIMIS stations in California. The feature layer is part of a web map designed to help identify gaps in CIMIS station data coverage in the state, based on distance and elevation criteria.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a03d8d8165741799feaaa868fe09f49
- Service: https://services.arcgis.com/aa38u6OgfNoCkTJ6/arcgis/rest/services/CIMIS_Gap_Map_Visualization_Elevation_Reclassified_WFL1/FeatureServer
- Layer: `Active CIMIS Stations` (`esriGeometryPoint`)
- Owner: `Stanley.Mubako@water.ca.gov_DWR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
