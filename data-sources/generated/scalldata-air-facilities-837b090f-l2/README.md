# SCAllData — Air Facilities

WorldWideView Rust data-source package for `arcgis.837b090f1342.l2`.

ArcGIS FeatureServer layer 'Air Facilities' from 'SCAllData'. Airport Data for the SC All Data Viewer

- ArcGIS item: https://www.arcgis.com/home/item.html?id=837b090f1342408aa34360f58e4390ba
- Service: https://services1.arcgis.com/mBK8wqXy5kTsaVZw/arcgis/rest/services/SCAllData/FeatureServer
- Layer: `Air Facilities` (`esriGeometryPoint`)
- Owner: `dwsmith_SCAC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
