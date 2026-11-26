# Ward 2020 — Wards

WorldWideView Rust data-source package for `arcgis.3b9a29f49e32.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Ward 2020'. Ward boundaries for the City of Saint Chalres. Ward boundaries were updated in 2022 and this is now depreciatied. File name: Ward_Designation_Authoritative

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b9a29f49e324aeaa89cf2b86962da66
- Service: https://services.arcgis.com/p44fQSGBTnSRR4hh/arcgis/rest/services/Ward_Designation_Q42018R1/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `Chuckwl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
