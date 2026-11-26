# NIWA Cliflo Stns

WorldWideView Rust data-source package for `arcgis.85dcb7b4014d.l0`.

ArcGIS FeatureServer layer 'NIWA_CLIFLO_Stns' from 'NIWA_CLIFLO_Stns'. NIWA CLIFLO weather stations (that measure 2m soil moisture data, plus other values). Data available for download from https://cliflo.niwa.co.nz/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85dcb7b4014d4137819eb24dc685f266
- Service: https://services9.arcgis.com/ybkGHrHGmFqdhyOh/arcgis/rest/services/NIWA_CLIFLO_Stns/FeatureServer
- Layer: `NIWA_CLIFLO_Stns` (`esriGeometryPoint`)
- Owner: `geospatial@lynker-analytics.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
