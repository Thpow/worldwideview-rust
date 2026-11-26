# Waterway Attributes — TIDAL

WorldWideView Rust data-source package for `arcgis.cc0eadc17579.l0`.

ArcGIS FeatureServer layer 'TIDAL' from 'Waterway Attributes'. Waterway Attributes - Synergy AGOL dev feature layers to mock endpoints used for USAIMS Bridges tile Waterway Sections tab/page for USAIMS synergy aws app ww attribute shape creation via GeoJSON.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc0eadc17579454f8eaeee242ff12f8a
- Service: https://services1.arcgis.com/gHEKbPyUl4JoMXql/arcgis/rest/services/Waterway_Sections/FeatureServer
- Layer: `TIDAL` (`esriGeometryPoint`)
- Owner: `NNlee_SynergyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
