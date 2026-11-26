# Rio Grande Features — Rio Grande Stream Gauges

WorldWideView Rust data-source package for `arcgis.ae3dd3e7f38c.l12`.

ArcGIS FeatureServer layer 'Rio Grande Stream Gauges' from 'Rio Grande Features'. This feature layer displays information that can be used to evaluate drought risk in the Rio Grande watershed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae3dd3e7f38c48a9b162d58c846c302f
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Rio_Grande_Watershed_WFL1/FeatureServer
- Layer: `Rio Grande Stream Gauges` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
