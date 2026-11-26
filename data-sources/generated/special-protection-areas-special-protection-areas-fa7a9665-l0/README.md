# Special Protection Areas: Special Protection Areas

WorldWideView Rust data-source package for `arcgis.fa7a9665f8f7.l0`.

ArcGIS FeatureServer layer 'Special Protection Areas' from 'Special Protection Areas'. Special Protection Areas as defined by county environmental guidelines in Montgomery County, Maryland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa7a9665f8f749d6af31ccf7ac52b399
- Service: https://montgomeryplans.org/server9/rest/services/Overlays/Special_Protection_Areas/FeatureServer
- Layer: `Special Protection Areas` (`esriGeometryPolygon`)
- Owner: `cgmcgove`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
