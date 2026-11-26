# Light at Night — LAN 2020

WorldWideView Rust data-source package for `arcgis.2c2a22dd59b8.l1`.

ArcGIS FeatureServer layer 'LAN_2020' from 'Light at Night '. Satellite data on light at night

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c2a22dd59b84078b6e3dc041c61ebe2
- Service: https://services3.arcgis.com/HRuPlEcokYlz4mdz/arcgis/rest/services/Light_at_Night_/FeatureServer
- Layer: `LAN_2020` (`esriGeometryPolygon`)
- Owner: `Gemma.McNickle_QueensUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
