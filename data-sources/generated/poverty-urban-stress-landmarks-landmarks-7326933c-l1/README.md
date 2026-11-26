# Poverty & Urban Stress Landmarks

WorldWideView Rust data-source package for `arcgis.7326933c7667.l1`.

ArcGIS FeatureServer layer 'Landmarks' from 'Poverty & Urban Stress Landmarks'. UA, DMAB, and TIA to use as landmarks in PUD maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7326933c76674fe58b199d1b94624b70
- Service: https://services3.arcgis.com/9coHY2fvuFjG9HQX/arcgis/rest/services/PUDLandmarks/FeatureServer
- Layer: `Landmarks` (`esriGeometryPolygon`)
- Owner: `lsharp1_cotgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
