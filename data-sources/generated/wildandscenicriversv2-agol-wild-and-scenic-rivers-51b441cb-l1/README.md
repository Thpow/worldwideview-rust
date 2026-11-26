# Wildand Scenic Rivers V2 AGOL — Wild And Scenic Rivers

WorldWideView Rust data-source package for `arcgis.51b441cbfef6.l1`.

ArcGIS FeatureServer layer 'Wild And Scenic Rivers' from 'WildandScenicRiversV2_AGOL'. This polyline feature class depicts the classification of each wild and scenic river segment designated by Congress and the Secretary of the Interior for the United States and Puerto Rico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51b441cbfef6449889f03ca5d9339dd5
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/WildScenicRiversV2_AGOL/FeatureServer
- Layer: `Wild And Scenic Rivers` (`esriGeometryPolyline`)
- Owner: `cor_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
