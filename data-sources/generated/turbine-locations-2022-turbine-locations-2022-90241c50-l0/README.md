# Turbine Locations 2022

WorldWideView Rust data-source package for `arcgis.90241c50c289.l0`.

ArcGIS FeatureServer layer 'Turbine_Locations_2022' from 'Turbine_Locations_2022'. This layer describes modified wind turbine locations associated with the Rocky Forge wind farm in Botetourt County, VA. This layer is the updated version of Turbine_Locations_2021. Data was received from the Federal Aviation Administration (FAA) via Rockbridge Area Conservation Council.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90241c50c28947698aca58623947c473
- Service: https://services6.arcgis.com/cGI8zn9Oo7U9dF6z/arcgis/rest/services/Turbine_Locations_2022/FeatureServer
- Layer: `Turbine_Locations_2022` (`esriGeometryPoint`)
- Owner: `DPMC_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
