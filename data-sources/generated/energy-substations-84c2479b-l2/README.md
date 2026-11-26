# Energy — Substations

WorldWideView Rust data-source package for `arcgis.84c2479bc0cd.l2`.

ArcGIS FeatureServer layer 'Substations' from 'Energy'. Energy layers for Trustlands 2

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84c2479bc0cd4e01bd2353621252d609
- Service: https://services5.arcgis.com/rqsYvPKZmvSrSWbw/arcgis/rest/services/Energy/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `martinwi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
