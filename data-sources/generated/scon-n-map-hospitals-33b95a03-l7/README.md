# scon n map — Hospitals

WorldWideView Rust data-source package for `arcgis.33b95a031795.l7`.

ArcGIS FeatureServer layer 'Hospitals' from 'scon_n_map'. SCON(N) Catchment map. This map is intended to show the available tea farms within SCON(N) Catchment. SCON(N) Catchment map will serve as a corner stone for tracking, mapping,updating, land titles check ups and other field data collection uses.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33b95a031795440dbd50e54ae84cb85d
- Service: https://services9.arcgis.com/g8yz6WFPMjUDoxKn/arcgis/rest/services/scon_n_map/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `scon@twfa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
