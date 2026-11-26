# European Terrorism and Nighttime Lights 3D — europe nighttime lights boundaries

WorldWideView Rust data-source package for `arcgis.db52524bdde7.l0`.

ArcGIS FeatureServer layer 'europe_nighttime_lights_boundaries' from 'European Terrorism and Nighttime Lights 3D_WFL1'. European terrorist attacks overlaid with top 50% nighttime lights DN values. 3D height is a function of the number of casualties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db52524bdde74224a8a6bcfc75576d0c
- Service: https://services2.arcgis.com/bB9Y1bGKerz1PTl5/arcgis/rest/services/European_Terrorism_and_Nighttime_Lights_3D_WFL1/FeatureServer
- Layer: `europe_nighttime_lights_boundaries` (`esriGeometryPolygon`)
- Owner: `pforhan1@slu.edu_SLUSTL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
