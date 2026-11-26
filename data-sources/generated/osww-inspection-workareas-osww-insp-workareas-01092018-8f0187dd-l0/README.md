# OSWW Inspection Workareas

WorldWideView Rust data-source package for `arcgis.8f0187dd73db.l0`.

ArcGIS FeatureServer layer 'osww_insp_workareas_01092018' from 'OSWW Inspection Workareas'. Workareas for onsite wastewater system inspections (based on primary watersheds)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f0187dd73db4b22a82fc611f0836025
- Service: https://services1.arcgis.com/a7CWfuGP5ZnLYE7I/arcgis/rest/services/OSWW_inspection_workareas/FeatureServer
- Layer: `osww_insp_workareas_01092018` (`esriGeometryPolygon`)
- Owner: `benjamin.strauss@wake.gov_Wake`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
