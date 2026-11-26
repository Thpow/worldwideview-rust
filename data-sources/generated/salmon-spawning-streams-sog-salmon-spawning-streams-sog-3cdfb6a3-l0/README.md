# Salmon Spawning Streams (SOG)

WorldWideView Rust data-source package for `arcgis.3cdfb6a3ae11.l0`.

ArcGIS FeatureServer layer 'Salmon_Spawning_Streams_(SOG)' from 'Salmon Spawning Streams (SOG)'. Known salmon spawning locations in British Columbia. Source data from DataBC - Fisheries Inventory Summary System (FISS) Historic Spawning Zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3cdfb6a3ae114002a82dc581e75a603a
- Service: https://services7.arcgis.com/yHbO69mL1QTGCPQG/arcgis/rest/services/Salmon_Spawning_Streams_(SOG)/FeatureServer
- Layer: `Salmon_Spawning_Streams_(SOG)` (`esriGeometryPolyline`)
- Owner: `psf_salishsea`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
