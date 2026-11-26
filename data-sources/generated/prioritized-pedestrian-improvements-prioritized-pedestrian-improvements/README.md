# Prioritized Pedestrian Improvements

WorldWideView Rust data-source package for `arcgis.8e650eaa2606.l282`.

ArcGIS FeatureServer layer 'Prioritized Pedestrian Improvements' from 'Prioritized Pedestrian Improvements'. This dataset represents road centerlines (RCLs) for all named streets and private driveways in Snohomish County for use in the Washington State Next Generation 911 (NG911) program to support emergency call routing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e650eaa2606436d8d1926ae546c70a2
- Service: https://services3.arcgis.com/q5Jezm9AgzqyE7Q6/arcgis/rest/services/Prioritized_Pedestrian_Improvements/FeatureServer
- Layer: `Prioritized Pedestrian Improvements` (`esriGeometryPolyline`)
- Owner: `PSO_Transportation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
