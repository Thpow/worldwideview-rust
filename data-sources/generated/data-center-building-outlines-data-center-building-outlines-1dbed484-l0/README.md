# Data Center Building Outlines

WorldWideView Rust data-source package for `arcgis.1dbed4846ea6.l0`.

ArcGIS FeatureServer layer 'Data_Center_Building_Outlines' from 'Data_Center_Building_Outlines'. Existing data center buildings were digitized utilizing google earth imagery as of August 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1dbed4846ea64c31903f4183f081040e
- Service: https://services1.arcgis.com/MxjRokvPm7bjslyR/arcgis/rest/services/Data_Center_Building_Outlines/FeatureServer
- Layer: `Data_Center_Building_Outlines` (`esriGeometryPolygon`)
- Owner: `Doug.Gibson@loudoun.gov_LoudounGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
