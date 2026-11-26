# Earthquake Faults and Folds in the USA — California Offshore

WorldWideView Rust data-source package for `arcgis.54cd61fde80c.l0`.

ArcGIS FeatureServer layer 'California_Offshore' from 'Earthquake Faults and Folds in the USA'. This feature layer, utilizing data from the U.S. Geological Survey's Earthquake Hazards Program, displays known faults and folds in the U.S.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=54cd61fde80c405eba8514e946fa8e84
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Earthquake_Faults_and_Folds_in_the_USA/FeatureServer
- Layer: `California_Offshore` (`esriGeometryPolyline`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
