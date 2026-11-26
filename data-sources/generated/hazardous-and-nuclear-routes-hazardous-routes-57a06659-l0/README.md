# Hazardous and Nuclear Routes — Hazardous Routes

WorldWideView Rust data-source package for `arcgis.57a06659a85e.l0`.

ArcGIS FeatureServer layer 'HAZARDOUS_ROUTES' from 'Hazardous and Nuclear Routes'. This layer consists of lines and represents Hazardous and Nuclear Routes throughout Colorado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57a06659a85e48f78d39e1a652efd3e6
- Service: https://services.arcgis.com/yzB9WM8W0BO3Ql7d/arcgis/rest/services/Hazardous_Routes/FeatureServer
- Layer: `HAZARDOUS_ROUTES` (`esriGeometryPolyline`)
- Owner: `Freight_GIS_CDOT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
