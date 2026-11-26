# Global Drought Risk Features — National boundaries

WorldWideView Rust data-source package for `arcgis.3def15d405f2.l5`.

ArcGIS FeatureServer layer 'National boundaries' from 'Global Drought Risk Features'. This feature layer shows global drought risk.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3def15d405f2495d8668f6a0f9fc5b8e
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Global_drought_risk_WFL1/FeatureServer
- Layer: `National boundaries` (`esriGeometryPolygon`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
