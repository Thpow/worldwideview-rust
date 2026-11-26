# Newark Airport Interior Maps — Boarding Gate Aircraft

WorldWideView Rust data-source package for `arcgis.8363ae386c23.l0`.

ArcGIS FeatureServer layer 'BoardingGate_Aircraft' from 'Newark Airport Interior Maps_WFL1'. Newark Airport Floor Plans for Big Data POC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8363ae386c234789929b8786bc53200a
- Service: https://services3.arcgis.com/awtWdqghDC9EQIeb/arcgis/rest/services/Newark_Airport_Interior_Maps_WFL1/FeatureServer
- Layer: `BoardingGate_Aircraft` (`esriGeometryPoint`)
- Owner: `mbeavers_airports`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
