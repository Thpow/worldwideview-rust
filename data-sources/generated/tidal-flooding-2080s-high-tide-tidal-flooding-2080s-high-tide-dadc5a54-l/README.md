# Tidal Flooding — 2080s High Tide

WorldWideView Rust data-source package for `arcgis.dadc5a541e44.l0`.

ArcGIS FeatureServer layer 'Tidal Flooding: 2080s High Tide' from 'Tidal Flooding: 2080s High Tide'. This layer shows areas affected by tidal flooding with 2080s projected sea levels, using the National Oceanic and Atmospheric Administration’s (NOAA) Mean Higher High Water (MHHW) datum and the New York City Panel on Climate Change’s (NPCC) 2015 90th percentile sea level rise projections for the 2080s. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dadc5a541e444206b352aa10d5e5e42e
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/TidalFlooding_90thPercentile_2080s_Clipped/FeatureServer
- Layer: `Tidal Flooding: 2080s High Tide` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
