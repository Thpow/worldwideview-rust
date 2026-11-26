# Road Conditions — MBSRoads

WorldWideView Rust data-source package for `arcgis.66d59f48dd90.l0`.

ArcGIS FeatureServer layer 'MBSRoads' from 'RoadConditions'. Roads on the Mt. Baker-Snoqualmie National Forest to help inform the public about current road conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66d59f48dd904e0d9331f4e599003617
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/RoadConditions/FeatureServer
- Layer: `MBSRoads` (`esriGeometryPolyline`)
- Owner: `USFSRegion06`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
