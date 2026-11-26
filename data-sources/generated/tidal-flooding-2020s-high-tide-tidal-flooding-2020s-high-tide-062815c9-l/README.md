# Tidal Flooding — 2020s High Tide

WorldWideView Rust data-source package for `arcgis.062815c9a0b5.l0`.

ArcGIS FeatureServer layer 'Tidal Flooding: 2020s High Tide' from 'Tidal Flooding: 2020s High Tide'. This layer shows areas affected by tidal flooding for the 2020s, using the National Oceanic and Atmospheric Administration’s (NOAA) Mean Higher High Water (MHHW) datum and the New York City Panel on Climate Change’s (NPCC) 2015 90th percentile sea level rise projections for the 2020s. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=062815c9a0b54f35ad501fddc2b3d028
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/TidalFlooding_90thPercentile_2020s_Clipped/FeatureServer
- Layer: `Tidal Flooding: 2020s High Tide` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
