# SOE Water — Lake Monitoring sites

WorldWideView Rust data-source package for `arcgis.f9a872dbc6b0.l0`.

ArcGIS FeatureServer layer 'Lake Monitoring sites' from 'SOE_Water'. State of Environment Water monitoring sites in Northland

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9a872dbc6b04fab9d7473107812cb2b
- Service: https://services2.arcgis.com/J8errK5dyxu7Xjf7/arcgis/rest/services/SOE_Water/FeatureServer
- Layer: `Lake Monitoring sites` (`esriGeometryPoint`)
- Owner: `NRC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
