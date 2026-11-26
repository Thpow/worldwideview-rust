# Public Schools: LANDMARK_PublicSchools

WorldWideView Rust data-source package for `arcgis.ad22b0f0b9d2.l0`.

ArcGIS FeatureServer layer 'LANDMARK_PublicSchools' from 'Public Schools'. Created for general use by City staff. Used for both mapping and specific identification of buildings with a similar use. Also used by emergency responders for evacuation and if the school is a designated shelter.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad22b0f0b9d24f5ebb89460bfdd23e10
- Service: https://services1.arcgis.com/WnzC35krSYGuYov4/arcgis/rest/services/LANDMARK_PublicSchools_gdb/FeatureServer
- Layer: `LANDMARK_PublicSchools` (`esriGeometryPoint`)
- Owner: `Cambridge_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
