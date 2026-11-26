# Ergon Energy Electrical Network — Zone Substations (diana.vegamarin aurizonwebmap)

WorldWideView Rust data-source package for `arcgis.aee7fc602733.l0`.

ArcGIS FeatureServer layer 'Zone Substations' from 'Ergon Energy Electrical Network'. Extract of overhead and underground conductors, distribution and zone substations as at 03/01/2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aee7fc6027334d2eae4fb5be79429f19
- Service: https://services.arcgis.com/33eHbTVqo7gtiCE8/arcgis/rest/services/Network_Extract/FeatureServer
- Layer: `Zone Substations` (`esriGeometryPoint`)
- Owner: `diana.vegamarin_aurizonwebmap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
