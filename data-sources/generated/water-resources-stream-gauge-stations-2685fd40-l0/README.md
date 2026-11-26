# Water Resources — Stream Gauge Stations

WorldWideView Rust data-source package for `arcgis.2685fd405303.l0`.

ArcGIS FeatureServer layer 'Stream_Gauge_Stations' from 'Water Resources'. - The attribute table for all the datasets contains key information about each feature. - The occurrence of a feature does not necessarily mean that it is being used as a resource for the WRA or the island. - No data is to be shared or edited without permission from the Water Resources Authority. - Most datasets are updated frequently so the datase

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2685fd405303486eac471ff543f7ae20
- Service: https://services6.arcgis.com/3R3y1KXaPJ9BFnsU/arcgis/rest/services/Water_Resources/FeatureServer
- Layer: `Stream_Gauge_Stations` (`esriGeometryPoint`)
- Owner: `nepaportal_GOJ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
