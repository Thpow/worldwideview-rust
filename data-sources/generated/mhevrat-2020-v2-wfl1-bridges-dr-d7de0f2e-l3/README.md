# Mhevrat 2020 — Bridges DR

WorldWideView Rust data-source package for `arcgis.d7de0f2e2bf2.l3`.

ArcGIS FeatureServer layer 'Bridges DR' from 'MHEVRAT_2020_v2_WFL1'. This map was created on February 27th, 2023. Symbols were updated from "Equal Interval" to "Natural Break" in specific hazards analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d7de0f2e2bf245cba72cac929e047e0a
- Service: https://services2.arcgis.com/I9cUOJUZvdGAJncI/arcgis/rest/services/MHEVRAT_2020_v2_WFL1/FeatureServer
- Layer: `Bridges DR` (`esriGeometryPoint`)
- Owner: `zyang398_gtmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
