# HighSchoolZone: HighSchoolZone

WorldWideView Rust data-source package for `arcgis.137e350e8b5d.l0`.

ArcGIS FeatureServer layer 'HighSchoolZone' from 'HighSchoolZone'. The High School Zone layer contains enrollment areas for Sarasota County public elementary schools.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=137e350e8b5d4a858626996e94e70a5f
- Service: https://ags3.scgov.net/server/rest/services/Hosted/HighSchoolZone/FeatureServer
- Layer: `HighSchoolZone` (`esriGeometryPolygon`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
