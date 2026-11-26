# USFS Distrib buffers

WorldWideView Rust data-source package for `arcgis.8def37e8023d.l0`.

ArcGIS FeatureServer layer 'USFS_DISTRIB_buffers' from 'USFS_DISTRIB_buffers'. A feature layer of buffers around National Forests in the eastern United States. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8def37e8023d4f4189f3dcb5b203299a
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/USFS_DISTRIB_buffers/FeatureServer
- Layer: `USFS_DISTRIB_buffers` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
