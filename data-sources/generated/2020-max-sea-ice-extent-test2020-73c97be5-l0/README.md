# 2020 Max. Sea Ice Extent — Test2020

WorldWideView Rust data-source package for `arcgis.73c97be5e091.l0`.

ArcGIS FeatureServer layer 'Test2020' from '2020 Max. Sea Ice Extent'. Arctic sea ice extent for the month of March, the typical annual maximum of ice in this region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73c97be5e091478d8c8f93a0729cbe02
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Test2020/FeatureServer
- Layer: `Test2020` (`esriGeometryPolygon`)
- Owner: `mm.sappleton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
