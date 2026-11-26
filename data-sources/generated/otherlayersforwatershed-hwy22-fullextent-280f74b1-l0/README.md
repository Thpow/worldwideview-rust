# Otherlayersfor Watershed — Hwy22 fullextent

WorldWideView Rust data-source package for `arcgis.280f74b172ea.l0`.

ArcGIS FeatureServer layer 'Hwy22_fullextent' from 'OtherlayersforWatershed'. Features within the North Santiam Watershed boundary or within Marion County. Inlcudes the main highway, secondary streets, the ASR boundary, the watershed boundary, and city boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=280f74b172ea4f8caab3cc0ce66452d8
- Service: https://services.arcgis.com/kIA6yS9KDGqZL7U3/arcgis/rest/services/OtherlayersforWatershed/FeatureServer
- Layer: `Hwy22_fullextent` (`esriGeometryPolyline`)
- Owner: `SalemGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
