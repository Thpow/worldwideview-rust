# Climate Watch Square — Claimed Grid Cell

WorldWideView Rust data-source package for `arcgis.2d94e966ac56.l0`.

ArcGIS FeatureServer layer 'Claimed Grid Cell' from 'Climate Watch Square'. Climate Watch Square - Climate Watch program volunteers can cliam square from this feature layer. Each square has several species and a summer and winter value. Volunteers may claim one or many species by season (summer or winter). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d94e966ac564b339999b93cdac96641
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/ClaimedGridCell/FeatureServer
- Layer: `Claimed Grid Cell` (`esriGeometryPolygon`)
- Owner: `ryan.hobbs@audubon.org_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
