# FloodWatch — Tidal Flood Warnings

WorldWideView Rust data-source package for `arcgis.b625c636be32.l0`.

ArcGIS FeatureServer layer 'Tidal Flood Warnings' from 'FloodWatch'. Flood watch

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b625c636be32499d9d880d81d2cbfe38
- Service: https://services3.arcgis.com/dBlcVWoJgxxpCttN/arcgis/rest/services/floodwatch_prod/FeatureServer
- Layer: `Tidal Flood Warnings` (`esriGeometryPoint`)
- Owner: `MannGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
