# Tiger 2020 Boundaries — Tiger 2020 Blocks

WorldWideView Rust data-source package for `arcgis.e9b7eebd6e30.l0`.

ArcGIS FeatureServer layer 'Tiger 2020 Blocks' from 'Tiger 2020 Boundaries'. Blocks, block groups, counties, tracts, political townships, American Indian reservations, and military boundaries from 2020. The geography is from Census TIGER line files.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9b7eebd6e304675b9ae217f72d3084a
- Service: https://services1.arcgis.com/q2CglofYX6ACNEeu/arcgis/rest/services/Tiger_2020_Boundaries/FeatureServer
- Layer: `Tiger 2020 Blocks` (`esriGeometryPolygon`)
- Owner: `KansasGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
