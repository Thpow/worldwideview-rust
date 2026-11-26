# Global Oil and Gas Features — BE Ports

WorldWideView Rust data-source package for `arcgis.ec3ce98f7fbf.l41`.

ArcGIS FeatureServer layer 'BE_Ports' from 'Global Oil and Gas Features'. A global database of Oil and Gas Features, including oil fields, pipelines, power stations, wells, surface platforms etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec3ce98f7fbf41498a8fbd6f8ff441c1
- Service: https://services.arcgis.com/hVnyNvwbpFFPDV5j/arcgis/rest/services/Global_Oil_and_Gas_Features/FeatureServer
- Layer: `BE_Ports` (`esriGeometryPoint`)
- Owner: `natlu@pitzer.edu_claremont`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
