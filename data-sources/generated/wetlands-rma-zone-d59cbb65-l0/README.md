# Wetlands — rma zone

WorldWideView Rust data-source package for `arcgis.d59cbb65cbc1.l0`.

ArcGIS FeatureServer layer 'rma_zone' from 'Wetlands'. Resource Management Area and Resource Protection Area layers for Middlesex County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d59cbb65cbc1408ab5a3e312a02f0d86
- Service: https://services9.arcgis.com/UrElc2PRESEUr5jw/arcgis/rest/services/Wetlands/FeatureServer
- Layer: `rma_zone` (`esriGeometryPolygon`)
- Owner: `gnix`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
