# Water Valve: WATER_VALVE

WorldWideView Rust data-source package for `arcgis.c0f19ffa0e0c.l0`.

ArcGIS FeatureServer layer 'WATER_VALVE' from 'Water Valve'. Shows the location of water valves within the CoGC area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0f19ffa0e0c4d2a8e3d3b4206700a28
- Service: https://services.arcgis.com/3vStCH7NDoBOZ5zn/arcgis/rest/services/Water_Valve/FeatureServer
- Layer: `WATER_VALVE` (`esriGeometryPoint`)
- Owner: `opendata_goldcoast`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
