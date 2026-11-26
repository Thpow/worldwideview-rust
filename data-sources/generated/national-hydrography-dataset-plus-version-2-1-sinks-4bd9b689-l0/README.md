# National Hydrography Dataset Plus Version 2.1 — Sinks

WorldWideView Rust data-source package for `arcgis.4bd9b6892530.l0`.

ArcGIS FeatureServer layer 'Sinks' from 'National Hydrography Dataset Plus Version 2.1'. Lakes, ponds, streams, rivers, and other surface waters of the United States from the National Hydrography Database Plus version 2.1. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4bd9b6892530404abfe13645fcb5099a
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/NHDPlusV21/FeatureServer
- Layer: `Sinks` (`esriGeometryPoint`)
- Owner: `esri_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
