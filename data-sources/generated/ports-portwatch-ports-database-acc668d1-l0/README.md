# Ports — PortWatch ports database

WorldWideView Rust data-source package for `arcgis.acc668d199d1.l0`.

ArcGIS FeatureServer layer 'PortWatch_ports_database' from 'Ports'. PortWatch ports database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=acc668d199d1472abaaf2467133d4ca4
- Service: https://services9.arcgis.com/weJ1QsnbMYJlCHdG/arcgis/rest/services/PortWatch_ports_database/FeatureServer
- Layer: `PortWatch_ports_database` (`esriGeometryPoint`)
- Owner: `IMF-portwatch_imf_dataviz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
