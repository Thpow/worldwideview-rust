# Service Areas EWUS — Wastewater Service Area

WorldWideView Rust data-source package for `arcgis.2401b30a0805.l0`.

ArcGIS FeatureServer layer 'Wastewater Service Area' from 'ServiceAreasEWUS'. EPCOR USA Water and Wastewater Service Area Boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2401b30a08054724aa970ea09c596c88
- Service: https://services1.arcgis.com/v9DdOAEvgqIHMTjM/arcgis/rest/services/ServiceAreasEWUS/FeatureServer
- Layer: `Wastewater Service Area` (`esriGeometryPolygon`)
- Owner: `WaterOutages_EPCOR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
