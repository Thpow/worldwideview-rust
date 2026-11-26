# Census Blocks 2020 — Blocks

WorldWideView Rust data-source package for `arcgis.7048aab9cce3.l0`.

ArcGIS FeatureServer layer 'Blocks' from 'Census_Blocks_2020'. Census blocks are the smallest unit of geography for which population counts are reported in each decennial census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7048aab9cce34c9b8ab317b7f0478e1c
- Service: https://services5.arcgis.com/gRcZqepTaRC6tVZL/arcgis/rest/services/Census_Blocks_2020/FeatureServer
- Layer: `Blocks` (`esriGeometryPolygon`)
- Owner: `ncleg.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
