# Calvin Ecosystem Preserve and Native Gardens — Public Trails

WorldWideView Rust data-source package for `arcgis.c23f1f39fdfc.l0`.

ArcGIS FeatureServer layer 'Public Trails' from 'Calvin Ecosystem Preserve and Native Gardens_WFL1'. This map shows the location of each distinct natural community present at Calvin Ecosystem Preserve and Native Gardens. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c23f1f39fdfc4887abbf553e98e87539
- Service: https://services2.arcgis.com/DBcRJmfPI2l07jMS/arcgis/rest/services/Calvin_Ecosystem_Preserve_and_Native_Gardens_WFL1/FeatureServer
- Layer: `Public Trails` (`esriGeometryPolyline`)
- Owner: `ecoCalvinGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
