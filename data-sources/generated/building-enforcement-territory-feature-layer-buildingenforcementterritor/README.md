# Building Enforcement Territory

WorldWideView Rust data-source package for `arcgis.1746c9a0c1f1.l0`.

ArcGIS FeatureServer layer 'BuildingEnforcementTerritory' from 'Building Enforcement Territory Feature Layer'. This layer delineates the territories assigned to various roles within the Building Enforcement Staff, including Building Compliance Officers, Building Compliance Officer 2, Enforcement Building Inspectors, Unsafe Structures Building Inspectors, and Field Unit Supervisors. The territories are represented as polygons, each associated with specific s

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1746c9a0c1f1472b99e87bd152d86937
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/BuildingEnforcementTerritory_gdb/FeatureServer
- Layer: `BuildingEnforcementTerritory` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
