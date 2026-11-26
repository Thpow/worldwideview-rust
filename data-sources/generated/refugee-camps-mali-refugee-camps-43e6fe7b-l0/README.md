# Mali Refugee Camps

WorldWideView Rust data-source package for `arcgis.43e6fe7b25ea.l0`.

ArcGIS FeatureServer layer 'Mali_Refugee_Camps' from 'Refugee Camps'.  This feature class depicts Refugees/IDPs in the Republic of Mali.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43e6fe7b25ea4c9083c12c6c5f7f3a8b
- Service: https://services5.arcgis.com/cuQhNeNcUrgLmYGD/arcgis/rest/services/Mali_Refugee_Camps/FeatureServer
- Layer: `Mali_Refugee_Camps` (`esriGeometryPoint`)
- Owner: `ian_wma`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
