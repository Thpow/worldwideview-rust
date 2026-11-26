# River mile locations on 7.5' quad maps in Oregon — quad rivermiles

WorldWideView Rust data-source package for `arcgis.017f92c77a23.l0`.

ArcGIS FeatureServer layer 'quad_rivermiles' from 'River mile locations on 7.5' quad maps in Oregon'. River mile locations from the U.S. Geological Survey 7.5' (1:24,000-scale) quadrangle maps for Oregon.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=017f92c77a23497a9cf514af63a569a3
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Quad_rivermiles/FeatureServer
- Layer: `quad_rivermiles` (`esriGeometryPoint`)
- Owner: `Oregon_OWRD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
