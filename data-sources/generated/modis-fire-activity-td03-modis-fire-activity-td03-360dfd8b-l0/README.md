# MODIS Fire Activity TD03

WorldWideView Rust data-source package for `arcgis.360dfd8b9d59.l0`.

ArcGIS FeatureServer layer 'MODIS_Fire_Activity_TD03' from 'MODIS Fire Activity TD03'. Thermal activity detected by the MODIS sensors on the NASA Aqua and Terra satellites during 48 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=360dfd8b9d5943c3805e62d956e8b6e4
- Service: https://services8.arcgis.com/TRbKbEKVKCF4tDjK/arcgis/rest/services/MODIS_Fire_Activity_TD03/FeatureServer
- Layer: `MODIS_Fire_Activity_TD03` (`esriGeometryPoint`)
- Owner: `romain_armand_ens`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
