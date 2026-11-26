# Water Outages & Traffic Impact - Public View — Asset Repair Notification

WorldWideView Rust data-source package for `arcgis.c814ee45a73c.l0`.

ArcGIS FeatureServer layer 'Asset_Repair_Notification' from 'Water Outages & Traffic Impact - Public View'. A GIS dataset of active water and wastewater repair work that includes water service interruptions and/or traffic impact. This map shows both municipal and private repairs and allows residents to visually view what repair impacts may be present in their area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c814ee45a73c4756a23ad0f81df06b4d
- Service: https://services6.arcgis.com/ONZht79c8QWuX759/arcgis/rest/services/Councillor_Notification_of_Utility_Repair_-_Public_View/FeatureServer
- Layer: `Asset_Repair_Notification` (`esriGeometryPoint`)
- Owner: `alexandre.nunes@peelregion.ca_RegionofPeel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
