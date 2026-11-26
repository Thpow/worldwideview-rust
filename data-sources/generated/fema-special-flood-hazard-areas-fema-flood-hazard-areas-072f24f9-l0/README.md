# FEMA Special Flood Hazard Areas — FEMA Flood Hazard Areas

WorldWideView Rust data-source package for `arcgis.072f24f92dbd.l0`.

ArcGIS FeatureServer layer 'FEMA Flood Hazard Areas' from 'FEMA Special Flood Hazard Areas'. FEMA Special Flood Hazard Areas for Wake County, NC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=072f24f92dbd46c28412c9d6c5e927fe
- Service: https://services1.arcgis.com/a7CWfuGP5ZnLYE7I/arcgis/rest/services/FEMA_Special_Flood_Hazard_Areas_2015/FeatureServer
- Layer: `FEMA Flood Hazard Areas` (`esriGeometryPolygon`)
- Owner: `WakeCountyGovernment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
