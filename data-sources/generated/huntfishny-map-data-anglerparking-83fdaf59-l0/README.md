# HuntFishNY Map Data — Angler Parking

WorldWideView Rust data-source package for `arcgis.83fdaf5977c9.l0`.

ArcGIS FeatureServer layer 'AnglerParking' from 'HuntFishNY_Map_Data'. Authoritative map layers and data tables for the HuntFish NY mobile apps. Layer and field names are a published contract with iOS and Android — do not rename them.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83fdaf5977c94ee88e730e89d1e65f8a
- Service: https://services8.arcgis.com/Gm8ErzzGAy0cDiBa/arcgis/rest/services/HuntFishNY_Map_Data/FeatureServer
- Layer: `AnglerParking` (`esriGeometryPoint`)
- Owner: `bicko_gdi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
