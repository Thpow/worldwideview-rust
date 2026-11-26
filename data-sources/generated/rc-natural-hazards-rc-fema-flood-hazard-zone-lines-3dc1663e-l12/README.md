# RC Natural Hazards — RC FEMA Flood Hazard Zone Lines

WorldWideView Rust data-source package for `arcgis.3dc1663e4104.l12`.

ArcGIS FeatureServer layer 'RC_FEMA_Flood_Hazard_Zone_Lines' from 'RC_NATURAL_HAZARDS'. Natural hazards within Riverside County, CA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3dc1663e4104445b82a84df1cc34fbed
- Service: https://services9.arcgis.com/RW9zgSBVIaMvWfEq/arcgis/rest/services/RC_NATURAL_HAZARDS/FeatureServer
- Layer: `RC_FEMA_Flood_Hazard_Zone_Lines` (`esriGeometryPolyline`)
- Owner: `iwagoladmin_DHS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
