# SLCPD_Patrol_Areas: SLCPD Patrol Areas

WorldWideView Rust data-source package for `arcgis.541e375cec12.l0`.

ArcGIS FeatureServer layer 'SLCPD Patrol Areas' from 'SLCPD_Patrol_Areas'. Current St. Louis County Patrol areas. Updated: June 27, 2017

- ArcGIS item: https://www.arcgis.com/home/item.html?id=541e375cec124c1893d26fb66c70893f
- Service: https://services2.arcgis.com/w657bnjzrjguNyOy/arcgis/rest/services/SLCPD_Patrol_Areas/FeatureServer
- Layer: `SLCPD Patrol Areas` (`esriGeometryPolygon`)
- Owner: `aorscheln_slcpd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
