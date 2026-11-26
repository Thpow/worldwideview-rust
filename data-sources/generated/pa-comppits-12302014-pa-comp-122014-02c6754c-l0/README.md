# PA Comp 122014

WorldWideView Rust data-source package for `arcgis.02c6754c006d.l0`.

ArcGIS FeatureServer layer 'PA_Comp_122014' from 'PA_CompPits_12302014'. Compressor stations and pits in Pennsylvania

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02c6754c006d4c72bcb9628985710d4d
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/PA_CompPits_12302014/FeatureServer
- Layer: `PA_Comp_122014` (`esriGeometryPoint`)
- Owner: `FracTrackerAlliance`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
