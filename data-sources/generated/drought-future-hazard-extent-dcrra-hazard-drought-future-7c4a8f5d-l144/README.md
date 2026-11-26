# Drought (Future) - Hazard Extent - DCRRA — hazard drought future

WorldWideView Rust data-source package for `arcgis.7c4a8f5dbe16.l144`.

ArcGIS FeatureServer layer 'hazard_drought_future' from 'Drought (Future) - Hazard Extent  - DCRRA'. This future drought hazard layer identifies areas where the 50-year return period 12-month Standardized Precipitation Evapotranspiration Index (SPEI) value (2041-2070, median of 25 global climate models assuming SSP5-8.5) exceeds the threshold for extreme drought (SPEI less than -2).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c4a8f5dbe164ccdbc5b775379aa4bfe
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/hazard_drought_future/FeatureServer
- Layer: `hazard_drought_future` (`esriGeometryPolygon`)
- Owner: `PX.DCRRA.Edit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
