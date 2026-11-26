# Stormwater Flooding — Extreme Flood with 2080s Sea Levels

WorldWideView Rust data-source package for `arcgis.e7f970bc8d03.l0`.

ArcGIS FeatureServer layer 'Stormwater Flooding: Extreme Flood with 2080s Sea Levels' from 'Stormwater Flooding: Extreme Flood with 2080s Sea Levels'. This layer shows the areas with extreme flood risk with 2080s projected sea levels, using the National Oceanic and Atmospheric Administration’s (NOAA) Mean Higher High Water (MHHW) datum and the New York City Panel on Climate Change (NPCC)’s 2015 90th percentile sea level rise projections. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7f970bc8d03413e9a80e3924ff151ee
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/NYC_Stormwater_Flood_Map___Extreme_Flood_with_2080_Sea_Level_Rise/FeatureServer
- Layer: `Stormwater Flooding: Extreme Flood with 2080s Sea Levels` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
