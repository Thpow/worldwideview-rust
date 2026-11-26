# Refugee Points — Health Sites

WorldWideView Rust data-source package for `arcgis.31eeaf3b407a.l0`.

ArcGIS FeatureServer layer 'Health Sites' from 'REFUGEE POINTS'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=31eeaf3b407a486b8642ba430aa28280
- Service: https://services1.arcgis.com/ZGrptGlLV2IILABw/arcgis/rest/services/Refugee_Reception_Map_in_Poland_WFL1/FeatureServer
- Layer: `Health Sites` (`esriGeometryPoint`)
- Owner: `nicolas@ouutu.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
