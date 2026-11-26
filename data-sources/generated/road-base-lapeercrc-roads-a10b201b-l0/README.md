# Road Base — Lapeer CRC-Roads

WorldWideView Rust data-source package for `arcgis.a10b201bd035.l0`.

ArcGIS FeatureServer layer 'LapeerCRC-Roads' from 'Road_Base'. Act 51 Lengths of Roadway

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a10b201bd0354a18a0af9cc2b4206b2c
- Service: https://services8.arcgis.com/n1QQsnAVBkeegRxs/arcgis/rest/services/Road_Base/FeatureServer
- Layer: `LapeerCRC-Roads` (`esriGeometryPolyline`)
- Owner: `Lapeer_CRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
