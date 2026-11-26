# Evacuation Zones 2021 — Evacuation Zones

WorldWideView Rust data-source package for `arcgis.3a6edf209387.l0`.

ArcGIS FeatureServer layer 'Evacuation Zones' from 'Evacuation Zones 2021'. Hurricane evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a6edf20938743f9abc6499f9d9f0e50
- Service: https://services.arcgis.com/apTfC6SUmnNfnxuF/arcgis/rest/services/Evacuation_Zones_2021/FeatureServer
- Layer: `Evacuation Zones` (`esriGeometryPolygon`)
- Owner: `curt.walker.hc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
