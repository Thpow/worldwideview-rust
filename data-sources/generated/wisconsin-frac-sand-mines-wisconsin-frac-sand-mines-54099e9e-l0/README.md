# Wisconsin Frac Sand Mines

WorldWideView Rust data-source package for `arcgis.54099e9e2913.l0`.

ArcGIS FeatureServer layer 'Wisconsin_Frac_Sand_Mines' from 'Wisconsin Frac Sand Mines'. This is an inventory of all Wisconsin frac sand/silica sand mines and processing facilities including the recent Chieftain mines in Barron County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=54099e9e291347ce8225587ebb03c239
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/Wisconsin_Frac_Sand_Mines/FeatureServer
- Layer: `Wisconsin_Frac_Sand_Mines` (`esriGeometryPoint`)
- Owner: `maps_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
