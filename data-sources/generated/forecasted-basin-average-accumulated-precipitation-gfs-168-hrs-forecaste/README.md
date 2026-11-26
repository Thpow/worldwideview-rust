# Forecasted Basin-Average Accumulated Precipitation (GFS - 168 Hrs) — Forecasted Basin Average

WorldWideView Rust data-source package for `arcgis.f83c9942e820.l0`.

ArcGIS FeatureServer layer 'Forecasted_Basin_Average_Accumulated_Precipitation__GFS___168_Hrs__v2' from 'Forecasted Basin-Average Accumulated Precipitation (GFS - 168 Hrs)'. This feature layer presents the spatial distribution of accumulated precipitation across watershed sub‑basins based on GFS forecast data. It aggregates accumulated precipitation values over sub basins to provide average precipitation estimates within each sub basin, supporting weather and hydrological analyses.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f83c9942e8204395af90075558a4e8eb
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/GFS_SubBasins_Precipitation_Distribution_168_Hrs/FeatureServer
- Layer: `Forecasted_Basin_Average_Accumulated_Precipitation__GFS___168_Hrs__v2` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
