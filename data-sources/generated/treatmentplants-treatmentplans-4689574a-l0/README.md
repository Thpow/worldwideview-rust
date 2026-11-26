# Treatment Plants — Treatment Plans

WorldWideView Rust data-source package for `arcgis.4689574a9abd.l0`.

ArcGIS FeatureServer layer 'TreatmentPlans' from 'TreatmentPlants'. The network structure geospatial layer provides quality geospatial data of the City of Houston’s sewer collection system to wastewater Operations. This point feature class supports the City’s work management systems (IPS: Infor Public Sector; IMS: Infrastructure Management System), and web application (GIMS: geographic Information Management System

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4689574a9abd4bc68c58e85a9177879d
- Service: https://services.arcgis.com/NummVBqZSIJKUeVR/arcgis/rest/services/TreatmentPlants/FeatureServer
- Layer: `TreatmentPlans` (`esriGeometryPoint`)
- Owner: `e162186X`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
