# KCWTD Sewer

WorldWideView Rust data-source package for `arcgis.679111b50366.l0`.

ArcGIS FeatureServer layer 'KCWTD_Sewer' from 'KCWTD_Sewer'. An inventory of all King County Wastewater Treatment Division pipes, their attributes, and their locations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=679111b503664c369a8a91c634c436b0
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/KCWTD_Sewer/FeatureServer
- Layer: `KCWTD_Sewer` (`esriGeometryPolyline`)
- Owner: `crosss_kingcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
