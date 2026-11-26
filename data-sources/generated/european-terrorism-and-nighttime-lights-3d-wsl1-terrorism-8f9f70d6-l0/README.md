# European Terrorism and Nighttime Lights 3D WSL1 — terrorism

WorldWideView Rust data-source package for `arcgis.8f9f70d68432.l0`.

ArcGIS FeatureServer layer 'terrorism' from 'European Terrorism and Nighttime Lights 3D_WSL1'. European terrorist attacks overlaid with top 50% nighttime lights DN values. 3D height is a function of the number of casualties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f9f70d684324e0eaf5f18d91bded0b2
- Service: https://services2.arcgis.com/bB9Y1bGKerz1PTl5/arcgis/rest/services/European_Terrorism_and_Nighttime_Lights_3D_WSL1/FeatureServer
- Layer: `terrorism` (`esriGeometryPoint`)
- Owner: `pforhan1@slu.edu_SLUSTL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
