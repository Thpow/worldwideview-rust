# Maximum Quantitative Precipitation Forecast (QPF), Current Day, CA Hexagons — NDFD Max QPF Today

WorldWideView Rust data-source package for `arcgis.c277f995138d.l0`.

ArcGIS FeatureServer layer 'NDFD Max QPF Today' from 'Maximum Quantitative Precipitation Forecast (QPF), Current Day, CA Hexagons'. This layer displays the aggregated NWS National Digital Forecast Database (NDFD) Maximum Quantitative Precipitation (QPF) forecast for the Current Day, summarized across California-wide hexagonal grid cells.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c277f995138d4469aa5d1e7484a8072c
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/NDFD_Maximum_QPF_Today_view/FeatureServer
- Layer: `NDFD Max QPF Today` (`esriGeometryPolygon`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
