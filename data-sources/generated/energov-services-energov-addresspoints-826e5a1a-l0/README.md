# Energov services — Energov Address Points

WorldWideView Rust data-source package for `arcgis.826e5a1a90be.l0`.

ArcGIS FeatureServer layer 'Energov_AddressPoints' from 'Energov services'. Energov and some open data layers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=826e5a1a90be468aadb8dcf399dcf48f
- Service: https://services.arcgis.com/7ww0md22RA7aTw3W/arcgis/rest/services/Energov_services/FeatureServer
- Layer: `Energov_AddressPoints` (`esriGeometryPoint`)
- Owner: `vswampler`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
