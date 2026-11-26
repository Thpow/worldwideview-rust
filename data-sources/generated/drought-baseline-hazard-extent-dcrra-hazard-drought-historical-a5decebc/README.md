# hazard drought historical

WorldWideView Rust data-source package for `arcgis.a5decebcd094.l145`.

ArcGIS FeatureServer layer 'hazard_drought_historical' from 'Drought (Baseline) - Hazard Extent - DCRRA'. This is the input drought hazard data used for the Drought (Future) layer. It identifies areas where the 50-year return period 12-month Standardized Precipitation Evapotranspiration Index (SPEI) value (1950-2014, median of 25 global climate models assuming SSP5-8.5) exceeds the threshold for extreme drought (SPEI less than -2). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5decebcd09441e1bde9597d3de45b1e
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/hazard_drought_historical/FeatureServer
- Layer: `hazard_drought_historical` (`esriGeometryPolygon`)
- Owner: `PX.DCRRA.Edit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
