# DLH Aviation Map — Airport Surveillance Radar

WorldWideView Rust data-source package for `arcgis.a02e1dec6839.l6`.

ArcGIS FeatureServer layer 'Airport Surveillance Radar' from 'DLH Aviation Map_WFL1'. A map of various aviation features at DLH.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a02e1dec6839420aa89a740acf1857b1
- Service: https://services1.arcgis.com/4i2Ne2TbgUFXSe6g/arcgis/rest/services/DLH_Aviation_Map_WFL1/FeatureServer
- Layer: `Airport Surveillance Radar` (`esriGeometryPoint`)
- Owner: `mmoll@sehinc.com_SEH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
