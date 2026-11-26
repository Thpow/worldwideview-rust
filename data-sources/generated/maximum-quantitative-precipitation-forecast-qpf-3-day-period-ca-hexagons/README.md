# Maximum Quantitative Precipitation Forecast (QPF), 3-Day Period, CA Hexagons — NDFD Max QPF 3

WorldWideView Rust data-source package for `arcgis.deb61439e613.l0`.

ArcGIS FeatureServer layer 'NDFD Max QPF 3 Day Period' from 'Maximum Quantitative Precipitation Forecast (QPF), 3-Day Period, CA Hexagons'. This layer displays the aggregated NWS National Digital Forecast Database (NDFD) Maximum Quantitative Precipitation (QPF) forecast for the entire 3-Day Period (Current Day through Day 2), summarized across California-wide hexagonal grid cells.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=deb61439e61340099a52afe93cab06d8
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/NDFD_Maximum_QPF_Entire_3_Day_Period_view/FeatureServer
- Layer: `NDFD Max QPF 3 Day Period` (`esriGeometryPolygon`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
