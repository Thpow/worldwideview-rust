# Earthquake Faults and Folds in the USA — California Offshore (Federal User Community)

WorldWideView Rust data-source package for `arcgis.7ba828df9777.l0`.

ArcGIS FeatureServer layer 'California_Offshore' from 'Earthquake Faults and Folds in the USA'. This feature layer, utilizing data from the U.S. Geological Survey's Earthquake Hazards Program, displays known faults and folds in the United States. This layer is checked monthly for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ba828df977745f1a1e4b6cc79d6486a
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Earthquake_Faults_and_Folds_in_the_USA/FeatureServer
- Layer: `California_Offshore` (`esriGeometryPolyline`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
