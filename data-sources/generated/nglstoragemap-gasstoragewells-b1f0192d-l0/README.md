# NGL Storage Map — Gas Storage Wells

WorldWideView Rust data-source package for `arcgis.b1f0192d7b0d.l0`.

ArcGIS FeatureServer layer 'GasStorageWells' from 'NGLStorageMap'. A map of possibilities for natural gas liquid and natural gas storage in Appalachia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1f0192d7b0d4c87b4cd78594ef02192
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/NGLStorageMap/FeatureServer
- Layer: `GasStorageWells` (`esriGeometryPoint`)
- Owner: `maps_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
