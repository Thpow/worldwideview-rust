# Drone — Airports UK

WorldWideView Rust data-source package for `arcgis.248cd0ec68bb.l0`.

ArcGIS FeatureServer layer 'Airports_UK' from 'Drone'. TBC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=248cd0ec68bb4acfaa7696a5d77785af
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/Drone/FeatureServer
- Layer: `Airports_UK` (`esriGeometryPoint`)
- Owner: `bflanagan_bureau`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
