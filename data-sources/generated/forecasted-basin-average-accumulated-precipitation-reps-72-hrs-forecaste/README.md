# Forecasted Basin-Average Accumulated Precipitation (REPS - 72 Hrs) — Forecasted Basin Average

WorldWideView Rust data-source package for `arcgis.cb07111f30ac.l0`.

ArcGIS FeatureServer layer 'Forecasted_Basin_Average_Accumulated_Precipitation__REPS___72_Hrs_' from 'Forecasted Basin-Average Accumulated Precipitation (REPS - 72 Hrs)'. This polygon layer shows the spatial distribution of forecasted accumulated precipitation across watershed sub‑basins using data derived from the Regional Ensemble Prediction System (REPS). In other words, it aggregates precipitation amounts—computed from processed REPS forecast output (converted from GRIB2 files into raster [TIF] format)—over defi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb07111f30ac413c94f9b3ea0116c41c
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/REPS_SubBasins_Precipitation_Distribution_72_Hrs/FeatureServer
- Layer: `Forecasted_Basin_Average_Accumulated_Precipitation__REPS___72_Hrs_` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
