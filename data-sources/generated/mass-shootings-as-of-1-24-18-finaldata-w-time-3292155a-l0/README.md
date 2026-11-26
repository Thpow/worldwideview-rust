# Mass Shootings as of 1 24 18 — FinalData W Time

WorldWideView Rust data-source package for `arcgis.3292155a35e9.l0`.

ArcGIS FeatureServer layer 'FinalData_W_Time' from 'Mass_Shootings_as_of_1_24_18'. Locations of mass shootings as of 1/24/18. Source: http://www.gunviolencearchive.org/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3292155a35e94541887321aff8a2a457
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/Mass_Shootings_as_of_1_24_18/FeatureServer
- Layer: `FinalData_W_Time` (`esriGeometryPoint`)
- Owner: `CVaillancourt_EsriMedia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
