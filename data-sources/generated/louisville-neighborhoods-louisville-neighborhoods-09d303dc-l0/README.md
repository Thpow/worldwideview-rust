# Louisville Neighborhoods

WorldWideView Rust data-source package for `arcgis.09d303dcd2d8.l0`.

ArcGIS FeatureServer layer 'Louisville_Neighborhoods' from 'Louisville Neighborhoods'. Louisville divided by its neighborhoods, sourced from Kentucky State Data Center

- ArcGIS item: https://www.arcgis.com/home/item.html?id=09d303dcd2d84a6b92a78d9155f1b352
- Service: https://services1.arcgis.com/cRvLdSPAsRupRo7I/arcgis/rest/services/Louisville_Neighborhoods/FeatureServer
- Layer: `Louisville_Neighborhoods` (`esriGeometryPolygon`)
- Owner: `sgwill08`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
