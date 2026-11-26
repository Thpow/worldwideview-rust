# Wards (BC GIS Admin Team)

WorldWideView Rust data-source package for `arcgis.4d4694588586.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Wards'. Unitary ward boundaries in Buckinghamshire with their respective councillors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d469458858648488ac29fc708539ebc
- Service: https://services7.arcgis.com/uZqSSlRPLgqdItQE/arcgis/rest/services/Buckinghamshire_Wards/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `BC_GIS_Admin_Team`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
