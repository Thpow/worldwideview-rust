# Mean Minimum Temperature — NJ County Boundaries

WorldWideView Rust data-source package for `arcgis.1590d0cb9e5b.l0`.

ArcGIS FeatureServer layer 'NJ County Boundaries' from 'Mean Minimum Temperature_WFL1'. Mean minimum daily temperature is simulated using a grid over the state. The mean daily minimum temperature for the selected season is computed at each grid cell. The statewide seasonal mean is calculated by averaging these grid cell values over the whole state. Time periods are simulated using greenhouse gas emissions scenarios RCP 4.5 (moderate e

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1590d0cb9e5b4d00a5e33849c113ce81
- Service: https://services1.arcgis.com/ze0XBzU1FXj94DJq/arcgis/rest/services/Mean_Minimum_Temperature_WFL1/FeatureServer
- Layer: `NJ County Boundaries` (`esriGeometryPolygon`)
- Owner: `ljmarxen_rutgers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
