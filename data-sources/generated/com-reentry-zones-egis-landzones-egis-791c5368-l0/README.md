# CoM Reentry Zones EGIS — LandZones EGIS

WorldWideView Rust data-source package for `arcgis.791c5368b7f3.l0`.

ArcGIS FeatureServer layer 'LandZones_EGIS' from 'CoM Reentry Zones EGIS'. Refined re-entry zones by EGIS. Last updated March 13th, 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=791c5368b7f34e52a0be49614dc5795f
- Service: https://services3.arcgis.com/fsrDo0QMPlK9CkZD/arcgis/rest/services/CoM_Reentry_Zones_EGIS/FeatureServer
- Layer: `LandZones_EGIS` (`esriGeometryPolygon`)
- Owner: `PGehring_MC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
