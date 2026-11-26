# SLAMM 2022 - Initial Conditions — SLAMM2022 initial condition

WorldWideView Rust data-source package for `arcgis.43caa9451605.l5`.

ArcGIS FeatureServer layer 'SLAMM2022_initial_condition' from 'SLAMM 2022 - Initial Conditions'. Sea Level Affecting Marshes Model (SLAMM) for New Hampshire simulates the dominant processes involved in wetland conversion and shoreline modification under different scenarios of sea level rise. The models were run using 1.) protection off mode, depicting potential for marsh migration into upland despite development; and 2.) connectivity off, simu

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43caa94516054a9d8ff1c80708ea6324
- Service: https://services9.arcgis.com/wnvDDrXX8EouLkZP/arcgis/rest/services/initial_condition/FeatureServer
- Layer: `SLAMM2022_initial_condition` (`esriGeometryPolygon`)
- Owner: `NHGRANIT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
