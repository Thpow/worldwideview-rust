# Facebook for Good — FB Mobility Metrics

WorldWideView Rust data-source package for `arcgis.48cd4d3e22df.l0`.

ArcGIS FeatureServer layer 'FB_Mobility_Metrics' from 'Facebook for Good: Mobility Data (Latest Available)'. Measure of relative travel and how much people stayed home provided by Facebook Data for Good. Data is updated daily, is county-level and compares mobility in the date listed with two weeks prior to the COVID19 outbreak. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48cd4d3e22df4ec2b45c8d9b882aa685
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/FBCounties4_23/FeatureServer
- Layer: `FB_Mobility_Metrics` (`esriGeometryPolygon`)
- Owner: `napsgCS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
