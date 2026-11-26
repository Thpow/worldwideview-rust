# Wrc Maintenance Section Road Condition — Wrc Maintenance Section Routes

WorldWideView Rust data-source package for `arcgis.1fff4c44c2d5.l0`.

ArcGIS FeatureServer layer 'WrcMaintenanceSectionRoutes' from 'WrcMaintenanceSectionRoadCondition'. Winter road conditions based on maintenance section routes. Originates from Roads2020 where maintenance section routes are divided by District. Several road segments have been transferred to adjacent District that plow them.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1fff4c44c2d54bc7ae7830bd0ceccd02
- Service: https://services2.arcgis.com/aIrBD8yn1TDTEXoz/arcgis/rest/services/Wrc_Maintenance_Section_Road_Condition/FeatureServer
- Layer: `WrcMaintenanceSectionRoutes` (`esriGeometryPolyline`)
- Owner: `IDOTAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
