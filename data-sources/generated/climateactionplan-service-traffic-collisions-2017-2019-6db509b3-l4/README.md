# Climate Action Plan Service

WorldWideView Rust data-source package for `arcgis.6db509b389f0.l4`.

ArcGIS FeatureServer layer 'Traffic Collisions 2017 - 2019' from 'ClimateActionPlan_Service'. The map package contains a subset of data and layer configurations for the Oak Park Climate Resiliency story map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6db509b389f0494296ec9ef23cacb6b3
- Service: https://services5.arcgis.com/aymthbPDQOcCnuwg/arcgis/rest/services/ClimateActionPlan_Service/FeatureServer
- Layer: `Traffic Collisions 2017 - 2019` (`esriGeometryPoint`)
- Owner: `apump_OakParkIL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
