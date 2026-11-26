# Network Energex — Zone Substations

WorldWideView Rust data-source package for `arcgis.81fc10cb76d0.l0`.

ArcGIS FeatureServer layer 'Zone Substations' from 'Network_Energex'. Extract of overhead and underground conductors, distribution and zone substations, poles and pillars as at 9/10/2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=81fc10cb76d0473e874e170958353811
- Service: https://services.arcgis.com/bfVzktoY0OhzQCDj/arcgis/rest/services/Network_Energex/FeatureServer
- Layer: `Zone Substations` (`esriGeometryPoint`)
- Owner: `AGOL_ENERGEX_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
