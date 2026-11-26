# Road Maintenance Status — LCC Streets

WorldWideView Rust data-source package for `arcgis.3324dde3ca6d.l0`.

ArcGIS FeatureServer layer 'LCC Streets' from 'Road Maintenance Status'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3324dde3ca6d44999e587b5a4ed0ca0e
- Service: https://services-eu1.arcgis.com/9MmxkLJT84uEwsJx/arcgis/rest/services/Road_Maintenance_Status/FeatureServer
- Layer: `LCC Streets` (`esriGeometryPolyline`)
- Owner: `LCCOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
