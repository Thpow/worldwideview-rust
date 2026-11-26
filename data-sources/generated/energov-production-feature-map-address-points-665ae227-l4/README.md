# Energov Production Feature MAP — Address Points

WorldWideView Rust data-source package for `arcgis.665ae22757ca.l4`.

ArcGIS FeatureServer layer 'ADDRESS POINTS' from 'ENERGOV_PRODUCTION_FEATURE_MAP'. Data for ENERGOV production environment.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=665ae22757ca4cf59d45e3113b21d34d
- Service: https://services7.arcgis.com/z3I4HxFCWafiHSiG/arcgis/rest/services/ENERGOV_PRODUCTION_FEATURE_MAP/FeatureServer
- Layer: `ADDRESS POINTS` (`esriGeometryPoint`)
- Owner: `CityofEdinburg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
