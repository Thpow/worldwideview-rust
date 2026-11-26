# Unmanned Aerial Systems Guide — Airfield Points

WorldWideView Rust data-source package for `arcgis.84d2cde44e79.l1`.

ArcGIS FeatureServer layer 'Airfield Points' from 'UnmannedAerialSystems_Guide'. A map guide for Unmanned Aerial Systems (UAS) operators.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84d2cde44e7949fcb9c1cc6c89faa8d3
- Service: https://services.arcgis.com/xYjDUN35YwdCEcMm/arcgis/rest/services/UnmannedAerialSystems_Guide/FeatureServer
- Layer: `Airfield Points` (`esriGeometryPoint`)
- Owner: `BGIS_Fall2016_Noynay`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
