# Collector Miner Tracker — Illegal Gold Mines

WorldWideView Rust data-source package for `arcgis.1796adef50ef.l1`.

ArcGIS FeatureServer layer 'Illegal Gold Mines' from 'Collector_Miner_Tracker'. An Arc Collector map to track the activity and extent of illegal goldminning activities in Madre de Dios.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1796adef50ef4e26a57dc3c8f5db29b9
- Service: https://services.arcgis.com/9PtzeAadJyclx9t7/arcgis/rest/services/Collector_Miner_Tracker/FeatureServer
- Layer: `Illegal Gold Mines` (`esriGeometryPoint`)
- Owner: `PatChampagneAGIS_AGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
