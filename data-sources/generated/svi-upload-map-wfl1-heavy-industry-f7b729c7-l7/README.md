# SVI Upload Map — Heavy Industry

WorldWideView Rust data-source package for `arcgis.f7b729c708ec.l7`.

ArcGIS FeatureServer layer 'Heavy Industry' from 'SVI Upload Map_WFL1'. Social Vulnerability Index Map with 2010 and 2020 Vulnerability Layers, critical infrastructure and assets, and flooding. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f7b729c708ec4e73b30443f70ba5dfa1
- Service: https://services1.arcgis.com/s7sf6tjwacbC63i1/arcgis/rest/services/SVI_Upload_Map_WFL1/FeatureServer
- Layer: `Heavy Industry` (`esriGeometryPoint`)
- Owner: `joseph.dwyer_uvigeocas11`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
