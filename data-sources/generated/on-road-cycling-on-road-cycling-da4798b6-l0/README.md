# On Road Cycling

WorldWideView Rust data-source package for `arcgis.da4798b6145f.l0`.

ArcGIS FeatureServer layer 'On Road Cycling' from 'On Road Cycling'. This dataset is part of the HeritageMaps.ie Viewer, a web-based spatial data viewer which focuses on the built, cultural and natural heritage around Ireland and offshore. This data may have originated from a third party, please check the description to establish its origin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da4798b6145f41dbbf603ab0ea889cbd
- Service: https://services-eu1.arcgis.com/v5dOXTEOb7ZHdNyQ/arcgis/rest/services/On_Road_Cycling/FeatureServer
- Layer: `On Road Cycling` (`esriGeometryPolyline`)
- Owner: `Heritage_Council_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
