# PPNC Plant-Specific Buffers — Aermod Points

WorldWideView Rust data-source package for `arcgis.fff7245b8114.l0`.

ArcGIS FeatureServer layer 'Aermod_Points' from 'PPNC Plant-Specific Buffers'. PPNC 2022 eGRID power plants and their plant-specific buffers (AERMOD 2021) for the Power Plants and Neighboring Communities application

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fff7245b81144a3189140117c989a062
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/AERMOD/FeatureServer
- Layer: `Aermod_Points` (`esriGeometryPoint`)
- Owner: `wrenner.rylee_EPAEXT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
