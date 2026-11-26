# Telemetry 2015 — Telemetry Nodes 2015

WorldWideView Rust data-source package for `arcgis.3baf2406baf3.l0`.

ArcGIS FeatureServer layer 'Telemetry Nodes 2015' from 'Telemetry 2015'. Hakai telemetry network serves to link various scientific sensors on the Central Coast. The network uses sensors connected by repeater notes that relay data back to the Calvert Island field station. Nodes also exist at the Quadra Island facility.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3baf2406baf3450ea1b477ea429cbb43
- Service: https://services1.arcgis.com/TLdVcW1aE8FOKj1g/arcgis/rest/services/Telemetry2015/FeatureServer
- Layer: `Telemetry Nodes 2015` (`esriGeometryPoint`)
- Owner: `keith.holmes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
