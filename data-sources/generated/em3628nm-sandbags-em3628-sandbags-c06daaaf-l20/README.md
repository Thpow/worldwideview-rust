# EM3628NM Sandbags — EM3628 Sandbags

WorldWideView Rust data-source package for `arcgis.c06daaaff89f.l20`.

ArcGIS FeatureServer layer 'EM3628_Sandbags' from 'EM3628NM_Sandbags'. This layer displays the locations sandbag production, distribution, and staging/barricade locations for EM-3628-NM. This dataset is based off current operational needs and dynamics and is therefore subject to change.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c06daaaff89f4b6b934a2806dd8a3d05
- Service: https://services1.arcgis.com/yuDfGMaoVTcDkkTj/arcgis/rest/services/EM3628NM_Sandbags/FeatureServer
- Layer: `EM3628_Sandbags` (`esriGeometryPoint`)
- Owner: `admin_nmdhsem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
