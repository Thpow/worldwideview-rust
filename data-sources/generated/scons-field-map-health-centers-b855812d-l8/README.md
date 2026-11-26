# scons field map — Health Centers

WorldWideView Rust data-source package for `arcgis.b855812daccc.l8`.

ArcGIS FeatureServer layer 'Health_Centers' from 'scons_field_map'. Map required to check the update data and the working environment of Agronomists

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b855812daccc4968a7cb390e4e119786
- Service: https://services9.arcgis.com/g8yz6WFPMjUDoxKn/arcgis/rest/services/scons_field_map/FeatureServer
- Layer: `Health_Centers` (`esriGeometryPoint`)
- Owner: `scon@twfa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
