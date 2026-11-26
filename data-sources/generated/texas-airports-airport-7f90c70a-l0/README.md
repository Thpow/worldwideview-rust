# Texas Airports — Airport

WorldWideView Rust data-source package for `arcgis.7f90c70ab48c.l0`.

ArcGIS FeatureServer layer 'Airport' from 'Texas Airports'. Statewide point layer representing public and private airports.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f90c70ab48c40be827c354cfa9bd958
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/Texas_Airports/FeatureServer
- Layer: `Airport` (`esriGeometryPoint`)
- Owner: `TPP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
