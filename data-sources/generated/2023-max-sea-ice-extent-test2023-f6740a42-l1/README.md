# 2023 Max. Sea Ice Extent — Test2023

WorldWideView Rust data-source package for `arcgis.f6740a42433c.l1`.

ArcGIS FeatureServer layer 'Test2023' from '2023 Max. Sea Ice Extent'. Arctic sea ice extent for the month of March, the typical annual maximum of ice in this region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6740a42433c4228a316630b32e1b2e2
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Test2023/FeatureServer
- Layer: `Test2023` (`esriGeometryPolygon`)
- Owner: `mm.sappleton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
