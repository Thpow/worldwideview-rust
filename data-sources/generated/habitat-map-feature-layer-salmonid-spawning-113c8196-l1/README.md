# Habitat Map ( ) — Salmonid Spawning

WorldWideView Rust data-source package for `arcgis.113c81962b08.l1`.

ArcGIS FeatureServer layer 'Salmonid Spawning' from 'Habitat Map (Feature Layer)'. Reference data for all of the separated out habitat points.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=113c81962b084abc94a478cb60087531
- Service: https://services9.arcgis.com/b7gM2tDfZZXVm1zK/arcgis/rest/services/SADAC_Habitat_Map_WFL1/FeatureServer
- Layer: `Salmonid Spawning` (`esriGeometryPoint`)
- Owner: `Hampshireavon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
