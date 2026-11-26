# Aerodrome — Aerodrome Civil

WorldWideView Rust data-source package for `arcgis.7ad940d6e155.l0`.

ArcGIS FeatureServer layer 'Aerodrome Civil' from 'Aerodrome'. Aerodromes within the Dutch FIR.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ad940d6e15544fcbdb10b0348547a95
- Service: https://services-eu1.arcgis.com/OtUwzhpKSdeXgRIB/arcgis/rest/services/Aerodrome_data/FeatureServer
- Layer: `Aerodrome Civil` (`esriGeometryPoint`)
- Owner: `LVNL_algemeen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
