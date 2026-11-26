# USGS Stream Gauges in DCR-DWSP Watersheds — USGS Stream Gages

WorldWideView Rust data-source package for `arcgis.0b22c70c1d51.l0`.

ArcGIS FeatureServer layer 'USGS Stream Gages' from 'USGS Stream Gauges in DCR-DWSP Watersheds'. Locations for USGS stream gauges in the Department of Conservation and Recreation (DCR), Division of Water Supply Protection (DWSP) watersheds of Quabbin, Ware River, Wachusett and Sudbury. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b22c70c1d5143d99972c3c9661d16b5
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/QWWS_USGS_Stream_Gauges/FeatureServer
- Layer: `USGS Stream Gages` (`esriGeometryPoint`)
- Owner: `DWSP_erica.tefft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
