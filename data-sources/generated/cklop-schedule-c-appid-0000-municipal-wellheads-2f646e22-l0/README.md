# CKLOP Schedule C AppID 0000 — Municipal Wellheads

WorldWideView Rust data-source package for `arcgis.2f646e220707.l0`.

ArcGIS FeatureServer layer 'Municipal Wellheads' from 'CKLOP Schedule C AppID_0000'. This group is showing layers for the CKL Official Plan Schedule C such as municipal wellheads, Salt vulnerable areas, Intake Protection zones, and wellhead protection areas. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2f646e22070747c0b61e10af22f8834e
- Service: https://services3.arcgis.com/RQBDTPtsbT0jebs7/arcgis/rest/services/CKLOP_Sched_C_AGOL/FeatureServer
- Layer: `Municipal Wellheads` (`esriGeometryPoint`)
- Owner: `ckl_agol_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
