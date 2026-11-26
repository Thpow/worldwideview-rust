# Bicycle Improvements

WorldWideView Rust data-source package for `arcgis.62cd60b6c373.l1`.

ArcGIS FeatureServer layer 'Bicycle Improvements' from 'Bicycle Improvements'. This dataset represents road centerlines (RCLs) for all named streets and private driveways in Snohomish County for use in the Washington State Next Generation 911 (NG911) program to support emergency call routing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=62cd60b6c3734934a0f99776b8c1d7e2
- Service: https://services3.arcgis.com/q5Jezm9AgzqyE7Q6/arcgis/rest/services/Bicycle_Improvements/FeatureServer
- Layer: `Bicycle Improvements` (`esriGeometryPolyline`)
- Owner: `PSO_Transportation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
