# SIS Network — Unified Freight Gateway (SIS)

WorldWideView Rust data-source package for `arcgis.0e3c5fd7e73a.l2`.

ArcGIS FeatureServer layer 'Unified Freight Gateway (SIS)' from 'SIS Network'. FL SIS Network, retrieved December 2025. Captures roads, railways, ports, and other features.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e3c5fd7e73a4ebdb84fc252a6eb4908
- Service: https://services5.arcgis.com/hUHgAsZW6zMLPuqs/arcgis/rest/services/SIS_Network/FeatureServer
- Layer: `Unified Freight Gateway (SIS)` (`esriGeometryPoint`)
- Owner: `rpg_kohl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
