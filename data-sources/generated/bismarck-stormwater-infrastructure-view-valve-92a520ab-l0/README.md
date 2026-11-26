# Bismarck Stormwater Infrastructure View — Valve

WorldWideView Rust data-source package for `arcgis.92a520ab9126.l0`.

ArcGIS FeatureServer layer 'Valve' from 'Bismarck Stormwater Infrastructure View'. Detailed stormwater infrastructure layers for Bismarck, including pipes, manholes, inlets, valves, pump stations, and detention ponds for comprehensive urban water management.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=92a520ab91264622b9332b0c50e1f9f9
- Service: https://services1.arcgis.com/XxHmL09eFqJWI0gE/arcgis/rest/services/Storm_view/FeatureServer
- Layer: `Valve` (`esriGeometryPoint`)
- Owner: `BismarckGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
