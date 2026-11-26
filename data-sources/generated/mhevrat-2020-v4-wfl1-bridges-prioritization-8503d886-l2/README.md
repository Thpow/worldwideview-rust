# Mhevrat 2020 — Bridges Prioritization

WorldWideView Rust data-source package for `arcgis.8503d886faf4.l2`.

ArcGIS FeatureServer layer 'Bridges Prioritization' from 'MHEVRAT_2020_v4_WFL1'. The MHEVRA Tool was updated on May 15th, 2023, and now includes suggested resilience improvement prioritization.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8503d886faf44b08a59d2376c51f8532
- Service: https://services2.arcgis.com/I9cUOJUZvdGAJncI/arcgis/rest/services/MHEVRAT_2020_v4_WFL1/FeatureServer
- Layer: `Bridges Prioritization` (`esriGeometryPoint`)
- Owner: `zyang398_gtmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
