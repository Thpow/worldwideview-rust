# Rail Network OSM — Railroads (OSM Centerline)

WorldWideView Rust data-source package for `arcgis.810ca1dc8e7f.l0`.

ArcGIS FeatureServer layer 'Railroads (OSM Centerline)' from 'Rail_Network_OSM'. This data set is used to know where all the active and usable rail lines are in the State of Oklahoma.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=810ca1dc8e7f4ed69057890bf281c313
- Service: https://services6.arcgis.com/RBtoEUQ2lmN0K3GY/arcgis/rest/services/Rail_Network_OSM/FeatureServer
- Layer: `Railroads (OSM Centerline)` (`esriGeometryPolyline`)
- Owner: `OKDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
