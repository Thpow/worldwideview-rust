# Manitoba Fishing Divisions: Fishing_Divisions

WorldWideView Rust data-source package for `arcgis.95c75eddebaa.l0`.

ArcGIS FeatureServer layer 'Fishing_Divisions' from 'Manitoba Fishing Divisions'. This is a polygon layer that outlines the four fishing divisions as well as special walleye areas in Manitoba.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95c75eddebaa43089d8ec6c47d40cdd5
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Manitoba_Fishing_Divisions/FeatureServer
- Layer: `Fishing_Divisions` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
