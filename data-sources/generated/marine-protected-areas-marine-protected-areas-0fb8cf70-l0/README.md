# Marine Protected Areas

WorldWideView Rust data-source package for `arcgis.0fb8cf707760.l0`.

ArcGIS FeatureServer layer 'Marine Protected Areas' from 'Marine_Protected_Areas'. Nature Conservation Marine Protected Areas (MPAs) can be designated by Scottish Ministers under the Marine and Coastal Access Act 2009 and the Marine (Scotland) Act 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0fb8cf7077604d7fa7c9367559befd7b
- Service: https://services1.arcgis.com/LM9GyVFsughzHdbO/arcgis/rest/services/Marine_Protected_Areas/FeatureServer
- Layer: `Marine Protected Areas` (`esriGeometryPolygon`)
- Owner: `SNH_Maps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
