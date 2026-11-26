# National Hydrography Dataset Plus High Resolution — Sinks (esri environment)

WorldWideView Rust data-source package for `arcgis.f1f45a3ba37a.l2`.

ArcGIS FeatureServer layer 'Sinks' from 'National Hydrography Dataset Plus High Resolution'. Lakes, ponds, streams, rivers, wetlands, and other hydrologic features of the United States from the National Hydrography Database Plus - High Resolution Release 2 (February 2025).(Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f1f45a3ba37a4f03a5f48d7454e4b654
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/NHDPlus_High_Resolution_9March2023_view/FeatureServer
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
