# MiddleSchoolZone: MiddleSchoolZone

WorldWideView Rust data-source package for `arcgis.b2395d3a9e8a.l0`.

ArcGIS FeatureServer layer 'MiddleSchoolZone' from 'MiddleSchoolZone'. The Middle School Zone layer contains enrollment areas for Sarasota County public elementary schools.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2395d3a9e8a4debb38ad5cefd65d08c
- Service: https://ags3.scgov.net/server/rest/services/Hosted/MiddleSchoolZone/FeatureServer
- Layer: `MiddleSchoolZone` (`esriGeometryPolygon`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
