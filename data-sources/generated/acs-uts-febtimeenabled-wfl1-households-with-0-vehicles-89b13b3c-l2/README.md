# ACS UTS Feb Time Enabled — Households with 0 vehicles

WorldWideView Rust data-source package for `arcgis.89b13b3c1b6d.l2`.

ArcGIS FeatureServer layer 'Households with 0 vehicles' from 'ACS_UTS_FebTimeEnabled_WFL1'. Time enabled feature listed as ACS Start Date and ACS End Date that are supposed to show the span of four years, but reflect one census data layer that reflects the ACS 5-year estimate.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=89b13b3c1b6d4818b3ec7e051ff013b3
- Service: https://services.arcgis.com/ak2bo87wLfUpMrt1/arcgis/rest/services/ACS_UTS_FebTimeEnabled_WFL1/FeatureServer
- Layer: `Households with 0 vehicles` (`esriGeometryPolygon`)
- Owner: `unpackingcensus_urichmond`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
