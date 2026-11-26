# WEVI EV Charging Stations

WorldWideView Rust data-source package for `arcgis.82bdac1f8ed4.l0`.

ArcGIS FeatureServer layer 'WEVI EV Charging Stations' from 'WEVI EV Charging Stations'. This layer presents the site locations awarded through Round 1 and Round 1.5 of the Wisconsin Electric Vehicle Infrastructure (WEVI) Program, which are Level 3 Direct Current Fast Charging (DCFC) stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82bdac1f8ed4472cad126417a29e8a0e
- Service: https://services5.arcgis.com/0pgGLzT0Nh7FVjon/arcgis/rest/services/Alternative_Fuel_Locations/FeatureServer
- Layer: `WEVI EV Charging Stations` (`esriGeometryPoint`)
- Owner: `klossjxcdm_WisDOT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
