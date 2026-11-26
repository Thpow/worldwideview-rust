# Tidal Flooding — 2100s High Tide

WorldWideView Rust data-source package for `arcgis.a6d4c7dc5e71.l0`.

ArcGIS FeatureServer layer 'Tidal Flooding: 2100s High Tide' from 'Tidal Flooding: 2100s High Tide'. This layer shows areas affected by tidal flooding with 2100 projected sea levels, using the National Oceanic and Atmospheric Administration’s (NOAA) Mean Higher High Water (MHHW) datum and the New York City Panel on Climate Change’s (NPCC) 2015 90th percentile sea level rise projections for 2100. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a6d4c7dc5e71468eb6ee186efcdc51cf
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/TidalFlooding_90thPercentile_2100s_Clipped/FeatureServer
- Layer: `Tidal Flooding: 2100s High Tide` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
