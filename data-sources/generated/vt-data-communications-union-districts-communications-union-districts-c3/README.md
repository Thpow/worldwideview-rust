# VT Data - Communications Union Districts

WorldWideView Rust data-source package for `arcgis.c3458224a4dd.l0`.

ArcGIS FeatureServer layer 'Communications Union Districts' from 'VT Data - Communications Union Districts'. Vermont town boundaries symbolized by Communications Union Districts (CUDs).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3458224a4dd4b3bbb5dd09c697cb07b
- Service: https://services3.arcgis.com/dOwqC45gjPkCyafh/arcgis/rest/services/Communication_Union_Districts/FeatureServer
- Layer: `Communications Union Districts` (`esriGeometryPolygon`)
- Owner: `VCBB_ADMIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
