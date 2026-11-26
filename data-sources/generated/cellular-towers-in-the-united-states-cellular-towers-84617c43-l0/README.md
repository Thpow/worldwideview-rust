# Cellular Towers in the United States — Cellular Towers

WorldWideView Rust data-source package for `arcgis.84617c4387cb.l0`.

ArcGIS FeatureServer layer 'Cellular_Towers' from 'Cellular_Towers_in_the_United_States'. This feature layer, utilizing data from Homeland Infrastructure Foundation-Level Data, displays cellular towers in the United States and its territories. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84617c4387cb4554bdfe5bdc1ef7d22b
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Cellular_Towers_in_the_United_States/FeatureServer
- Layer: `Cellular_Towers` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
