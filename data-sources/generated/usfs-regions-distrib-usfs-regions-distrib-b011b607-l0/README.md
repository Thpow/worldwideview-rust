# USFS Regions Distrib

WorldWideView Rust data-source package for `arcgis.b011b607ad01.l0`.

ArcGIS FeatureServer layer 'USFS_Regions_DISTRIB' from 'USFS_Regions_DISTRIB'. A feature layer of USDA Forest Service administrative regions in the eastern United States. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b011b607ad0149be8c9a9e972475ccfe
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/USFS_Regions_DISTRIB/FeatureServer
- Layer: `USFS_Regions_DISTRIB` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
