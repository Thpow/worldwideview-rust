# BLM Lands

WorldWideView Rust data-source package for `arcgis.dda3c1107b61.l0`.

ArcGIS FeatureServer layer 'BLM_Lands' from 'BLM_Lands'. The PAD-US geodatabase was originally developed to organize and assess the management status (i.e. apply 'GAP Status Code') of elements of biodiversity protection by identifying species and plant communities not adequately represented in existing conservation lands ( https://www.usgs.gov/core-science-systems/science-analytics-and-synthesis/gap ). I

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dda3c1107b6146a0bc4c97ff11af8724
- Service: https://services5.arcgis.com/XhZs5lLsWDmZpTlD/arcgis/rest/services/BLM_Lands/FeatureServer
- Layer: `BLM_Lands` (`esriGeometryPolygon`)
- Owner: `bhanceCLLC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
