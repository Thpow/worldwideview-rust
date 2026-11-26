# Web Data Static Layers — Parks and Recreation Locations

WorldWideView Rust data-source package for `arcgis.251de353f40e.l2`.

ArcGIS FeatureServer layer 'Parks_and_Recreation_Locations' from 'WebDataStaticLayers'. This is a feature layer containing data layers for use on the web that do not normally change, meaning they are primarily static. Some of these layers are maintained by Colleton County and others are maintained and/or obtained from outside organizations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=251de353f40e442ca5bfb16d5287f32e
- Service: https://services1.arcgis.com/m0cnLGKdhwao8WvM/arcgis/rest/services/WebDataStaticLayers/FeatureServer
- Layer: `Parks_and_Recreation_Locations` (`esriGeometryPoint`)
- Owner: `bill.addison.ccg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
