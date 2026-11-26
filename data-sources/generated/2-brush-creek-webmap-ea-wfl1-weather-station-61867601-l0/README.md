# 2 Brush Creek Webmap EA — Weather Station

WorldWideView Rust data-source package for `arcgis.61867601a65c.l0`.

ArcGIS FeatureServer layer 'Weather Station' from '2_Brush Creek_Webmap_EA_WFL1'. Brush Creek watershed map with a community science project and weather station at ETSU. It also shows USA flood hazard areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61867601a65c4a29af5ab70fa80b38ae
- Service: https://services5.arcgis.com/ZYK688A64hFRZ5yX/arcgis/rest/services/2_Brush_Creek_Webmap_EA_WFL1/FeatureServer
- Layer: `Weather Station` (`esriGeometryPoint`)
- Owner: `afriyie@etsu.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
