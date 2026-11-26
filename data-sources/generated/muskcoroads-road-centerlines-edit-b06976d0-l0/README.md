# MuskCoRoads — Road Centerlines Edit

WorldWideView Rust data-source package for `arcgis.b06976d09bb8.l0`.

ArcGIS FeatureServer layer 'Road Centerlines Edit' from 'MuskCoRoads'. Roads of Muskingum County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b06976d09bb84857875fce0e08d67d41
- Service: https://services5.arcgis.com/N1ybEAKiuuUIL8Mz/arcgis/rest/services/MuskCoRoads/FeatureServer
- Layer: `Road Centerlines Edit` (`esriGeometryPolyline`)
- Owner: `jdsmelker_muskcogis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
