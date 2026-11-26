# ATSRoute (kyamashita webgis)

WorldWideView Rust data-source package for `arcgis.36bf761e116a.l0`.

ArcGIS FeatureServer layer 'ATSRoute' from 'ATSRoute'. ATS Routes of the United States, Puerto Rico, and Virgin Islands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36bf761e116a4f7cbdf9d9009138fa49
- Service: https://services9.arcgis.com/cdccLpR4yujbZ02J/arcgis/rest/services/ATSRoute/FeatureServer
- Layer: `ATSRoute` (`esriGeometryPolyline`)
- Owner: `kyamashita_webgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
