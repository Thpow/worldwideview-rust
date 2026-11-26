# Maori Land Blocks 2017 — Maori Land Blocks

WorldWideView Rust data-source package for `arcgis.7073b312d0aa.l0`.

ArcGIS FeatureServer layer 'Maori_Land_Blocks' from 'Maori Land Blocks 2017'. Maori land blocks around New Zealand. Data provided by the Ministry for Justice and Ministry for Primary Industries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7073b312d0aa45ec9e8949d99883caab
- Service: https://services2.arcgis.com/97skzKG31fDSvRnN/arcgis/rest/services/Maori_Land_Blocks/FeatureServer
- Layer: `Maori_Land_Blocks` (`esriGeometryPolygon`)
- Owner: `tpkmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
