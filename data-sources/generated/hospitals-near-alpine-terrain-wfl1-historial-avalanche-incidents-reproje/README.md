# Hospitals Near Alpine Terrain — Historial Avalanche Incidents reprojected

WorldWideView Rust data-source package for `arcgis.65d3fe948776.l0`.

ArcGIS FeatureServer layer 'Historial_Avalanche_Incidents_reprojected' from 'Hospitals Near Alpine Terrain_WFL1'. A map of BC hospitals within 50km of alpine and sub-alpine terrain.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65d3fe948776490db716653163e757a0
- Service: https://services2.arcgis.com/NlsizNmbMFiinWw4/arcgis/rest/services/Hospitals_Near_Alpine_Terrain_WFL1/FeatureServer
- Layer: `Historial_Avalanche_Incidents_reprojected` (`esriGeometryPoint`)
- Owner: `vyau_UBCG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
