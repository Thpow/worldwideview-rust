# Rainfall 2020

WorldWideView Rust data-source package for `arcgis.7bfb9d524ac0.l0`.

ArcGIS FeatureServer layer 'Financial Year 2019/2020 - Total Rainfal' from 'Rainfall 2020'. This layer shows the key rainfall statistics for the Southeast Queensland region for the year 2019/2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7bfb9d524ac0435a8fb9169e86a18d17
- Service: https://services6.arcgis.com/sbUjYcF5FKWKRP5Q/arcgis/rest/services/Rainfall_2020/FeatureServer
- Layer: `Financial Year 2019/2020 - Total Rainfal` (`esriGeometryPolygon`)
- Owner: `mwalker_seqcatchments`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
