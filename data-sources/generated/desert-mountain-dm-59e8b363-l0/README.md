# Desert Mountain

WorldWideView Rust data-source package for `arcgis.59e8b3635d4a.l0`.

ArcGIS FeatureServer layer 'DM' from 'Desert Mountain'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=59e8b3635d4a439ca03f8137422243c8
- Service: https://services6.arcgis.com/hvDuIN6e7bxkHpdO/arcgis/rest/services/Desert_Mountain/FeatureServer
- Layer: `DM` (`esriGeometryPolygon`)
- Owner: `MKoneya@ScottsdaleAZ.gov_COS_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
