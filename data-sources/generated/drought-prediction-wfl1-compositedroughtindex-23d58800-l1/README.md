# Drought Prediction — Composite Drought Index

WorldWideView Rust data-source package for `arcgis.23d58800799c.l1`.

ArcGIS FeatureServer layer 'CompositeDroughtIndex' from 'Drought Prediction_WFL1'. Map showing time series trend analysis climatic variables of 5 Kenya's ASAL counties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=23d58800799c4f2aa01dd72e10c09291
- Service: https://services1.arcgis.com/IQkrFigagkCSClLX/arcgis/rest/services/Drought_Prediction_WFL1/FeatureServer
- Layer: `CompositeDroughtIndex` (`esriGeometryPolygon`)
- Owner: `SolutionsEngineers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
