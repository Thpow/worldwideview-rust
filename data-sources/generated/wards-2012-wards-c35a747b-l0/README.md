# WARDS 2012 — WARDS

WorldWideView Rust data-source package for `arcgis.c35a747b6f39.l0`.

ArcGIS FeatureServer layer 'WARDS' from 'WARDS_2012'. City Council Wards effective 2012 - 2022

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c35a747b6f3948d19912b1eb268f8996
- Service: https://services.arcgis.com/afSMGVsC7QlRK1kZ/arcgis/rest/services/WARDS/FeatureServer
- Layer: `WARDS` (`esriGeometryPolygon`)
- Owner: `City_of_Minneapolis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
