# Provincial Principal Residence Requirement Look-up Tool Data — ProvRes Requirements

WorldWideView Rust data-source package for `arcgis.69cce6d43743.l110`.

ArcGIS FeatureServer layer 'ProvRes_Requirements' from 'Provincial Principal Residence Requirement Look-up Tool Data'. This feature layer displays census subdivision and mountain resort boundaries for the Provincial Principal Residence Requirement Look-up Tool.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69cce6d437434fd587b658afe49c6651
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/ProvRes_Requirements/FeatureServer
- Layer: `ProvRes_Requirements` (`esriGeometryPolygon`)
- Owner: `ELYOUNG.BC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
