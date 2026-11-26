# World Refugees & IDPs — 2023

WorldWideView Rust data-source package for `arcgis.bbae643092be.l0`.

ArcGIS FeatureServer layer '2023' from 'World Refugees & IDPs'. This layer offers a comprehensive overview of global refugees and internally displaced persons (IDPs) from 2001 to 2023 for each country.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bbae643092be4a0097a1d43bb8b1082e
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/World_Refugees_WFL1/FeatureServer
- Layer: `2023` (`esriGeometryPolygon`)
- Owner: `mahmed_edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
