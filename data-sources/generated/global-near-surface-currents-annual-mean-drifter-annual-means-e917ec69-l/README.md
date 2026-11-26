# Global near-surface currents (annual mean) — drifter annual means

WorldWideView Rust data-source package for `arcgis.e917ec6986ac.l0`.

ArcGIS FeatureServer layer 'drifter_annual_means' from 'Global near-surface currents (annual mean)'. A drifter-derived annualy climatology of global near-surface currents. Satellite-tracked SVP drifting buoys provide observations of near-surface circulation at unprecedented resolution.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e917ec6986ac46a28f86b4270fb88af4
- Service: https://services.arcgis.com/d3voDfTFbHOCRwVR/arcgis/rest/services/Annual_mean_drifter_speed_WFL1/FeatureServer
- Layer: `drifter_annual_means` (`esriGeometryPoint`)
- Owner: `katie.ecospatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
