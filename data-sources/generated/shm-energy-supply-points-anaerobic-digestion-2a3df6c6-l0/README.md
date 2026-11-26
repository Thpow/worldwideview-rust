# SHM Energy Supply Points — Anaerobic Digestion

WorldWideView Rust data-source package for `arcgis.2a3df6c66259.l0`.

ArcGIS FeatureServer layer 'Anaerobic Digestion' from 'SHM Energy Supply Points'. Existing and planned energy supply points in Scotland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a3df6c66259439cbd09aab358321835
- Service: https://services-eu1.arcgis.com/2REzQtl8TdVlI8S0/arcgis/rest/services/Energy_Supply_Points/FeatureServer
- Layer: `Anaerobic Digestion` (`esriGeometryPoint`)
- Owner: `tom.fitzgerald_edinclimate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
