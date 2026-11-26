# Flood Alert Map — Hospitals

WorldWideView Rust data-source package for `arcgis.652b21b847a1.l7`.

ArcGIS FeatureServer layer 'Hospitals' from 'Flood Alert Map_WFL1'. This web map shows live stream gauges, emergency shelters and hospitals for flood. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=652b21b847a14ab9b2218f4949d50fe9
- Service: https://services1.arcgis.com/M68M8H7oABBFs1Pf/arcgis/rest/services/Flood_Alert_Map_WFL1/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `rxf16_TxSt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
