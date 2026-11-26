# Incorporated Cities: Incorporated Cities

WorldWideView Rust data-source package for `arcgis.a4fdfd47e9eb.l0`.

ArcGIS FeatureServer layer 'Incorporated Cities' from 'Incorporated Cities'. Incorp23_1. Primary usage for CAL FIRE is for identifying incorporated areas, which are not eligible for State Responsibility Area (SRA) designation. City data is maintained by the Board of Equalization (BOE), and this dataset is derived and adjusted to suit the Department's purposes. Secondary usages are for cartographic purposes, e.g. adding city

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4fdfd47e9eb45f68ff183dd66a12814
- Service: https://services2.arcgis.com/Uq9r85Potqm3MfRV/arcgis/rest/services/incorp_wm/FeatureServer
- Layer: `Incorporated Cities` (`esriGeometryPolygon`)
- Owner: `cdfwgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
