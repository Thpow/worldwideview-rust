# fix view — fix

WorldWideView Rust data-source package for `arcgis.3a3b08243193.l0`.

ArcGIS FeatureServer layer 'fix' from 'fix_v2_view'. Tropical cyclone fix positions (sourced from the Bureau of Meterology). This layer is available in the Australian Tree Crop Map: Severe Weather App, for full functionality please launch the app here: https://experience.arcgis.com/experience/d05d3a711d32406c8295b4f864c6bc34/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a3b08243193439cb969b0843262ca1e
- Service: https://services5.arcgis.com/3foZbDxfCo9kcPwP/arcgis/rest/services/fix_v2_view/FeatureServer
- Layer: `fix` (`esriGeometryPoint`)
- Owner: `AARSC_UNE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
