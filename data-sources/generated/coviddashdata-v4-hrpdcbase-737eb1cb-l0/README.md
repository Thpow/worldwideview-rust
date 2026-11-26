# COVID Dash Data — HRPDCbase

WorldWideView Rust data-source package for `arcgis.737eb1cbcffb.l0`.

ArcGIS FeatureServer layer 'HRPDCbase' from 'COVIDDashData_v4'. Data that powers the COVID dashboard

- ArcGIS item: https://www.arcgis.com/home/item.html?id=737eb1cbcffb4132a0dce3ede8af57f3
- Service: https://services3.arcgis.com/IFfZzsUkSirJaEqg/arcgis/rest/services/COVIDDashData_v4/FeatureServer
- Layer: `HRPDCbase` (`esriGeometryPolygon`)
- Owner: `hrpdcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
