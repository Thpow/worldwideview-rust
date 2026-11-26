# Bi-Variate Drought Hexbins — Drought80to100 Pct

WorldWideView Rust data-source package for `arcgis.07041e4b5d99.l1`.

ArcGIS FeatureServer layer 'Drought80to100Pct' from 'Bi-Variate Drought Hexbins'. Hexagonally arranged dots grouped by drought frequency and colored by drought intensity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=07041e4b5d9943bca5c06c6e125cda59
- Service: https://services.arcgis.com/nGt4QxSblgDfeJn9/arcgis/rest/services/Bi_Variate_Hex_Dots/FeatureServer
- Layer: `Drought80to100Pct` (`esriGeometryPoint`)
- Owner: `j_nelson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
