# CA_EVACUATIONS: CA_EVACUATIONS

WorldWideView Rust data-source package for `arcgis.15fb71971c72.l0`.

ArcGIS FeatureServer layer 'CA_EVACUATIONS' from 'CA_EVACUATIONS'. This feature service is an aggregation of multiple California County Evacuation Zone services, and Genasys. The schema used mirrors the Genasys schema. To find out any information about any County, please contact that County directly. This data is provided as is and is referential only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15fb71971c7246338440d39b9f158bd7
- Service: https://services3.arcgis.com/uknczv4rpevve42E/arcgis/rest/services/CA_EVACUATIONS_PROD/FeatureServer
- Layer: `CA_EVACUATIONS` (`esriGeometryPolygon`)
- Owner: `CDT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
