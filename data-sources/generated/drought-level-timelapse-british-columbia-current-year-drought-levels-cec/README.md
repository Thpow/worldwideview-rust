# Drought Level Timelapse - British Columbia - Current Year — Drought Levels

WorldWideView Rust data-source package for `arcgis.cec2c9c114e6.l25`.

ArcGIS FeatureServer layer 'Drought_Levels' from 'Drought Level Timelapse - British Columbia - Current Year'. A geographic referenced layer of the drought levels from the current season that may be utilized as a resource for drought tracking and decision support during core drought seasons in British Columbia. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cec2c9c114e641dcb69e571f366eaa85
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/Historical_Drought/FeatureServer
- Layer: `Drought_Levels` (`esriGeometryPolygon`)
- Owner: `EM.Drought`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
