# Global Power Plants — global power plant database (Esri Tutorials)

WorldWideView Rust data-source package for `arcgis.edb501331dbf.l1`.

ArcGIS FeatureServer layer 'global_power_plant_database' from 'Global Power Plants'. The Global Power Plant Database is a comprehensive, open source database of power plants around the world (version 1.1 -- June 2018)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=edb501331dbf4331a62ea5e888023e95
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/global_power_plant_database_June_2018/FeatureServer
- Layer: `global_power_plant_database` (`esriGeometryPoint`)
- Owner: `Esri_Tutorials`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
