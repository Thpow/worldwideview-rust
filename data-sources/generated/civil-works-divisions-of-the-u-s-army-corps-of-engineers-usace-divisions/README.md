# Civil Works Divisions of the U.S. Army Corps of Engineers — USACE Divisions

WorldWideView Rust data-source package for `arcgis.c67bbf7a478f.l0`.

ArcGIS FeatureServer layer 'USACE_Divisions' from 'Civil Works Divisions of the U.S. Army Corps of Engineers'. This feature layer, utilizing data from the U.S. Army Corps of Engineers, portrays Civil Works Divisions in the United States. This layer is checked monthly for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c67bbf7a478f4d1bb44b99ea2814f11d
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Civil_Works_Divisions_of_the_US__Army_Corps_of_Engineers/FeatureServer
- Layer: `USACE_Divisions` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
