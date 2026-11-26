# Coastal High Hazard Area

WorldWideView Rust data-source package for `arcgis.5f4fd00b4963.l0`.

ArcGIS FeatureServer layer 'CoastalHighHazardArea' from 'Coastal High Hazard Area'. Coastal High Hazard Area for Lee County, Florida depicted on Map 5-A of the Lee Plan

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5f4fd00b49634eb2b29c1476cea8a7b5
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/CoastalHighHazardArea/FeatureServer
- Layer: `CoastalHighHazardArea` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
