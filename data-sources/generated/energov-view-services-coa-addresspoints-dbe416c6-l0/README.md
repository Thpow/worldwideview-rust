# Energov View Services — COA Address Points

WorldWideView Rust data-source package for `arcgis.dbe416c6599d.l0`.

ArcGIS FeatureServer layer 'COA_AddressPoints' from 'Energov View Services'. Energov Services

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbe416c6599d4fac8d19b4d13841b7d2
- Service: https://services.arcgis.com/7ww0md22RA7aTw3W/arcgis/rest/services/Energov_services_view/FeatureServer
- Layer: `COA_AddressPoints` (`esriGeometryPoint`)
- Owner: `vswampler`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
