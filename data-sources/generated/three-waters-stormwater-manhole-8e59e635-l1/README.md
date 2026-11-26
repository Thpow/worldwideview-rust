# Three Waters — Stormwater Manhole

WorldWideView Rust data-source package for `arcgis.8e59e6356bc2.l1`.

ArcGIS FeatureServer layer 'Stormwater Manhole' from 'Three Waters'. The Three Waters network of the Queenstown Lakes District - Stormwater, Wastewater, and Watersupply assets

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e59e6356bc2492d8c1e8a7db09bc8a0
- Service: https://gis.qldc.govt.nz/server/rest/services/ThreeWaters/Three_Waters/FeatureServer
- Layer: `Stormwater Manhole` (`esriGeometryPoint`)
- Owner: `QLDCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
