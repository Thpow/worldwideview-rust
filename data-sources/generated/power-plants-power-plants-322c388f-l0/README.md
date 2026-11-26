# Power Plants (intern ft)

WorldWideView Rust data-source package for `arcgis.322c388f1219.l0`.

ArcGIS FeatureServer layer 'Power_Plants' from 'Power Plants'. This data was created for the purpose of identifying and providing detailed information on operable electric generating plants in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=322c388f12194f8da365c4a7296466c8
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/Power_Plants/FeatureServer
- Layer: `Power_Plants` (`esriGeometryPoint`)
- Owner: `intern_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
