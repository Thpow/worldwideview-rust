# RFD_CurrentIncidents: RFD_CurrentIncidents

WorldWideView Rust data-source package for `arcgis.34109ce70d6f.l0`.

ArcGIS FeatureServer layer 'RFD_CurrentIncidents' from 'RFD_CurrentIncidents'. Active incidents from CAD. FS is overwritten every x minutes by Python script from sql db.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34109ce70d6f4e49b661c65e2f9643e7
- Service: https://services.arcgis.com/KII0S5XRkpE66Ngk/arcgis/rest/services/RFD_CurrentIncidents/FeatureServer
- Layer: `RFD_CurrentIncidents` (`esriGeometryPoint`)
- Owner: `EMAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
