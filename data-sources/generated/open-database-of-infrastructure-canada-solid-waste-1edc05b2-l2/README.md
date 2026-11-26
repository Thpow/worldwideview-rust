# Open Database of Infrastructure - Canada — Solid Waste

WorldWideView Rust data-source package for `arcgis.1edc05b2e59c.l2`.

ArcGIS FeatureServer layer 'Solid Waste' from 'Open Database of Infrastructure - Canada'. The database is a collection of open data collected by Statistics Canada, containing the types and locations of selected infrastructure across Canada within three categories: Energy, Transport and Utilities. Data is current to 2024

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1edc05b2e59c41b08440111efedda62f
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Open_Database_of_Infrastructure/FeatureServer
- Layer: `Solid Waste` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
