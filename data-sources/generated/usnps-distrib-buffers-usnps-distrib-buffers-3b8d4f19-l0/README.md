# USNPS Distrib buffers

WorldWideView Rust data-source package for `arcgis.3b8d4f190934.l0`.

ArcGIS FeatureServer layer 'USNPS_DISTRIB_buffers' from 'USNPS_DISTRIB_buffers'. A feature layer of buffers around National Parks in the eastern United States. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b8d4f19093449d293e6d98f841491ff
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/USNPS_DISTRIB_buffers/FeatureServer
- Layer: `USNPS_DISTRIB_buffers` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
