# ROMO GEOL Glaciers

WorldWideView Rust data-source package for `arcgis.dc3673f9c206.l0`.

ArcGIS FeatureServer layer 'Glaciers' from 'ROMO_GEOL_Glaciers'. Rocky Mountain National Park - Glaciers (Public, Open Data)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc3673f9c2064d85b20de01032d13aa2
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/ROMO_HYDRO_Glaciers_pt_NAD83_1/FeatureServer
- Layer: `Glaciers` (`esriGeometryPoint`)
- Owner: `romo_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
