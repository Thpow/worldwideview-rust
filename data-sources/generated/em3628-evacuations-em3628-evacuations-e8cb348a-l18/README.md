# EM3628 Evacuations

WorldWideView Rust data-source package for `arcgis.e8cb348a038d.l18`.

ArcGIS FeatureServer layer 'EM3628_Evacuations' from 'EM3628_Evacuations'. This layer consists of locations under evacuation orders for EM-3628-NM. This dataset is based off current operational needs and dynamics and is therefore subject to change.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8cb348a038d413f925d2d2621696ac7
- Service: https://services1.arcgis.com/yuDfGMaoVTcDkkTj/arcgis/rest/services/EM3628_Evacuations/FeatureServer
- Layer: `EM3628_Evacuations` (`esriGeometryPoint`)
- Owner: `admin_nmdhsem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
