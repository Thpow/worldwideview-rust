# Parks Layers for Public App — Parks as points

WorldWideView Rust data-source package for `arcgis.c15bd0f35670.l0`.

ArcGIS FeatureServer layer 'Parks as points' from 'Parks Layers for Public App'. Layers for public facing Parks app, for searching for parks, trails and amenities 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c15bd0f356704fbdb6c782340d03e6c7
- Service: https://services1.arcgis.com/bdNW31y6IKgbNazg/arcgis/rest/services/Parks_Layer_for_Public_App/FeatureServer
- Layer: `Parks as points` (`esriGeometryPoint`)
- Owner: `EastGwillMap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
