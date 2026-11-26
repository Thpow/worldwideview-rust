# CDEM Localities — Marae Location

WorldWideView Rust data-source package for `arcgis.34ececdc3dc7.l1`.

ArcGIS FeatureServer layer 'Marae Location' from 'CDEM Localities'. Location of marae, schools, walking tracks, roads, highways and towns for use in Tsunami Evacuation Zones maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34ececdc3dc74737915e86e8aefa42d5
- Service: https://services9.arcgis.com/QYNojhn6G3lxeEgh/arcgis/rest/services/CDEMLocalities/FeatureServer
- Layer: `Marae Location` (`esriGeometryPoint`)
- Owner: `NorthlandCDEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
