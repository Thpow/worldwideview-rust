# Water Supply Control

WorldWideView Rust data-source package for `arcgis.8ae974868416.l1`.

ArcGIS FeatureServer layer 'Kenya OSM Water towers (1:10,000,000)' from 'Water Supply Control'. This service includes information about the supply of groundwater and surface water in a given land area, including its ownership, control and access.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ae9748684164474a7006db325bc3154
- Service: https://services1.arcgis.com/cc7nIINtrZ67dyVJ/arcgis/rest/services/Water_Supply_Control/FeatureServer
- Layer: `Kenya OSM Water towers (1:10,000,000)` (`esriGeometryPoint`)
- Owner: `cwt_project`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
