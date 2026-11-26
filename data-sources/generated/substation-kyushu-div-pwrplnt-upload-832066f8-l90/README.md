# Substation Kyushu div — PwrPlnt Upload

WorldWideView Rust data-source package for `arcgis.832066f8d919.l90`.

ArcGIS FeatureServer layer 'PwrPlnt_Upload' from 'Substation_Kyushu_div'. 変電所（Substation）九州電力

- ArcGIS item: https://www.arcgis.com/home/item.html?id=832066f8d91942efa031cb722fa771fd
- Service: https://services6.arcgis.com/sHqbS37vOcgCANsO/arcgis/rest/services/Substation_Kyushu_div/FeatureServer
- Layer: `PwrPlnt_Upload` (`esriGeometryPoint`)
- Owner: `Renewable_EI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
