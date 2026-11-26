# NCWRC CWD Surveillance Areas Current Season View — CWD Survillance Areas

WorldWideView Rust data-source package for `arcgis.96ba60247e5c.l10`.

ArcGIS FeatureServer layer 'CWDSurvillanceAreas' from 'NCWRC CWD Surveillance Areas Current Season View'. The CWD Surveillance Areas – Current Season view displays only the active Chronic Wasting Disease (CWD) Surveillance and Management Area boundaries designated for the current surveillance season. This view allows staff, partners, and internal stakeholders to quickly reference the boundaries and regulations currently in effect.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=96ba60247e5c4f288e24e58d06655c3f
- Service: https://services1.arcgis.com/YfqBAUM5nWR3yhGP/arcgis/rest/services/NCWRC_CWD_Surveillance_Areas_Current_Season_View/FeatureServer
- Layer: `CWDSurvillanceAreas` (`esriGeometryPolygon`)
- Owner: `cyrenea.millberry@ncwildlife.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
