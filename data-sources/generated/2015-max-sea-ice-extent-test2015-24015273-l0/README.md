# 2015 Max. Sea Ice Extent — Test2015

WorldWideView Rust data-source package for `arcgis.240152730c47.l0`.

ArcGIS FeatureServer layer 'Test2015' from '2015  Max. Sea Ice Extent'. Arctic sea ice extent for the month of March, the typical annual maximum of ice in this region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=240152730c474b62a05e8703d9304b70
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Test2015/FeatureServer
- Layer: `Test2015` (`esriGeometryPolygon`)
- Owner: `mm.sappleton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
