# Forecasted Basin-Average Accumulated Precipitation - GEPS 384 hrs — Forecasted Basin Average

WorldWideView Rust data-source package for `arcgis.7f7096f07041.l0`.

ArcGIS FeatureServer layer 'Forecasted_Basin_Average_Accumulated_Precipitation___GEPS_384_hrs' from 'Forecasted Basin-Average Accumulated Precipitation - GEPS 384 hrs'. Shows sub-basin-averaged precipitation from the GEPS ensemble, reflecting the mean (or other metrics) of multiple ensemble members. Useful to understand probabilistic rainfall/snowfall expectations for each watershed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f7096f070414ba9b6095159367ce237
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/GEPS_SubBasins_Precipitation_Distribution_384_hrs/FeatureServer
- Layer: `Forecasted_Basin_Average_Accumulated_Precipitation___GEPS_384_hrs` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
