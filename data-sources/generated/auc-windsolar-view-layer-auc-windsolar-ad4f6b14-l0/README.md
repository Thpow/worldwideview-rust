# AUC WindSolar View Layer — AUC WindSolar

WorldWideView Rust data-source package for `arcgis.ad4f6b1424d9.l0`.

ArcGIS FeatureServer layer 'AUC_WindSolar' from 'AUC_WindSolar View Layer'. Polygon layer showing the location of wind and solar generation projects in Alberta. Data from the Alberta Utilities Commission (AUC) and showing power plants that have been approved, constructed and operating, have been approved by the AUC and not yet constructed, or where applicants have applied to the AUC for approval.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad4f6b1424d9430fb1b7fda4cdd08f34
- Service: https://services5.arcgis.com/6czaFAhUmpKiwuMe/arcgis/rest/services/AUC_WindSolar_View_Layer/FeatureServer
- Layer: `AUC_WindSolar` (`esriGeometryPolygon`)
- Owner: `cthomas.aeso`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
