# NHD Plus High Res Line Features — Sinks

WorldWideView Rust data-source package for `arcgis.01432d9c3213.l2`.

ArcGIS FeatureServer layer 'Sinks' from 'NHD Plus High Res Line Features'. Lakes, ponds, streams, rivers, wetlands, and other hydrologic features of the United States from the National Hydrography Database High Resolution Plus.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01432d9c32134173b37b20d68f2a16f2
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/NHDPlus_High_Resolution_9March2023_view/FeatureServer
- Layer: `Sinks` (`esriGeometryPoint`)
- Owner: `cdfwgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
