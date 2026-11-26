# Utah Water Related Land Use

WorldWideView Rust data-source package for `arcgis.e3e7fc9316bb.l0`.

ArcGIS FeatureServer layer 'WaterRelatedLandUse' from 'Utah Water Related Land Use'. Yearly layer of agricultural and other water-related land use and crop types in and around Utah, updated for 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3e7fc9316bb4ad09474401ff46e734f
- Service: https://services1.arcgis.com/99lidPhWCzftIe9K/arcgis/rest/services/WaterRelatedLandUse/FeatureServer
- Layer: `WaterRelatedLandUse` (`esriGeometryPolygon`)
- Owner: `UtahAGRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
