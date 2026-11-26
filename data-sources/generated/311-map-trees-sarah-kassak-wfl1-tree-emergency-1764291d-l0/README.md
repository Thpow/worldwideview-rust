# 311 Map Trees Sarah Kassak — Tree Emergency

WorldWideView Rust data-source package for `arcgis.1764291d15d7.l0`.

ArcGIS FeatureServer layer 'Tree Emergency' from '311 Map Trees_ Sarah Kassak_WFL1'. Interactive map of open Pittsburgh 311 tree removal requests showing routine, high-priority, and emergency calls.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1764291d15d74469a1ac7b5dce1fa14c
- Service: https://services6.arcgis.com/AdlDd2etTGmxcPk0/arcgis/rest/services/311_Map_Trees__Sarah_Kassak_WFL1/FeatureServer
- Layer: `Tree Emergency` (`esriGeometryPoint`)
- Owner: `skassak`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
