# Rivers PWCs Allowed

WorldWideView Rust data-source package for `arcgis.180279a6bfe2.l0`.

ArcGIS FeatureServer layer 'Rivers_PWCs_Allowed' from 'Rivers_PWCs_Allowed'. The river segments in Oregon where Personal Watercraft (PWCs) aka "jet skis" are allowed to operate. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=180279a6bfe24ea99479836f6eb36cbd
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Rivers_PWCs_Allowed/FeatureServer
- Layer: `Rivers_PWCs_Allowed` (`esriGeometryPolygon`)
- Owner: `Joe.Severson_OSMB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
