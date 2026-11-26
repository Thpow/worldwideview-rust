# Manitoba Drought Monitoring — Drought Monitor Reservoirs

WorldWideView Rust data-source package for `arcgis.74032213d813.l0`.

ArcGIS FeatureServer layer 'Drought_Monitor_Reservoirs' from 'Manitoba Drought Monitoring: Reservoir Conditions'. Feature layer of the locations of 15 reservoirs in southern Manitoba that are monitored to track water availability, including possible water shortages.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74032213d8134415836f3a9e82333d95
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Drought_Monitor_Reservoirs/FeatureServer
- Layer: `Drought_Monitor_Reservoirs` (`esriGeometryPoint`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
