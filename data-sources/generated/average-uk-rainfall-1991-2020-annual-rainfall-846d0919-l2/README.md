# Annual Rainfall (khall@esriuk.com Esri Ukeducation)

WorldWideView Rust data-source package for `arcgis.846d09196fa9.l2`.

ArcGIS FeatureServer layer 'Annual_Rainfall' from 'Average UK Rainfall (1991-2020)'. UK average rainfall 1991-2020 - Including average monthly accumulations. Data for 5km x 5km grid squares. From Met Office Had-UK data set and based on climate observations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=846d09196fa94461b1422b72d45e43e1
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/Annual_Rainfall_1971_2020/FeatureServer
- Layer: `Annual_Rainfall` (`esriGeometryPolygon`)
- Owner: `khall@esriuk.com_EsriUkeducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
