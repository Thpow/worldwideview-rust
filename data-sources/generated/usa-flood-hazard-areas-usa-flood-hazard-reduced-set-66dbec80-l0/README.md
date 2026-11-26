# USA Flood Hazard Areas — USA Flood Hazard Reduced Set (justin.greco@raleighnc.gov ral)

WorldWideView Rust data-source package for `arcgis.66dbec8086ba.l0`.

ArcGIS FeatureServer layer 'USA_Flood_Hazard_Reduced_Set' from 'USA Flood Hazard Areas'. This feature layer displays Flood Hazard Areas from the Flood Insurance Rate Map created by the Federal Emergency Management Agency.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66dbec8086ba4870babcad6773497101
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Flood_Hazard_Reduced_Set_gdb/FeatureServer
- Layer: `USA_Flood_Hazard_Reduced_Set` (`esriGeometryPolygon`)
- Owner: `justin.greco@raleighnc.gov_ral`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
