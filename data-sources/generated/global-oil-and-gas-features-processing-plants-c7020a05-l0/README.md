# Global Oil and Gas Features — Processing Plants

WorldWideView Rust data-source package for `arcgis.c7020a05cdd0.l0`.

ArcGIS FeatureServer layer 'Processing_Plants' from 'Global Oil and Gas Features'. A global database of Oil and Gas Features, including oil fields, pipelines, power stations, wells, surface platforms etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7020a05cdd04281b191b3fb96717ad1
- Service: https://services2.arcgis.com/xsh7pVZv42relbEf/arcgis/rest/services/Global_Oil_and_Gas_Features/FeatureServer
- Layer: `Processing_Plants` (`esriGeometryPoint`)
- Owner: `BucknellGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
