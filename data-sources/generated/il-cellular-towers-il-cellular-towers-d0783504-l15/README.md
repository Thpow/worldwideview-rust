# IL Cellular Towers

WorldWideView Rust data-source package for `arcgis.d0783504ca22.l15`.

ArcGIS FeatureServer layer 'IL_Cellular_Towers' from 'IL_Cellular_Towers'. Cellular Towers in the United States service from HIFLD queried for Illinois.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0783504ca224749bd99c141245090a0
- Service: https://services.arcgis.com/R0IGaIgf2sox9aCY/arcgis/rest/services/IL_Cellular_Towers/FeatureServer
- Layer: `IL_Cellular_Towers` (`esriGeometryPoint`)
- Owner: `bdudek1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
