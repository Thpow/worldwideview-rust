# Hurricane Prep — Evacuation Centers

WorldWideView Rust data-source package for `arcgis.ed73cadac8c3.l0`.

ArcGIS FeatureServer layer 'Evacuation_Centers' from 'HurricanePrep'. A database that houses hurricane prep and recovery data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed73cadac8c348e98f582d691c0f0da1
- Service: https://services.arcgis.com/5iWzb1srkjPDXmpL/arcgis/rest/services/HurricanePrep/FeatureServer
- Layer: `Evacuation_Centers` (`esriGeometryPoint`)
- Owner: `jcenteno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
