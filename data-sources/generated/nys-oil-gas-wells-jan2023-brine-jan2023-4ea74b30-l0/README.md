# NYS oil gas wells Jan2023 — Brine Jan2023

WorldWideView Rust data-source package for `arcgis.4ea74b30c528.l0`.

ArcGIS FeatureServer layer 'Brine_Jan2023' from 'NYS_oil_gas_wells_Jan2023'. Downloaded and processed to shapefile from .csv by FracTracker Alliance, 7 February 2023. Data source: NYS DEC, https://www.dec.ny.gov/energy/1603.html.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ea74b30c52845f39e36e9b2196d0330
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/NYS_oil_gas_wells_Jan2023/FeatureServer
- Layer: `Brine_Jan2023` (`esriGeometryPoint`)
- Owner: `FTKaren`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
