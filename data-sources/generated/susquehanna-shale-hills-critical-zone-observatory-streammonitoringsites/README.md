# Susquehanna Shale Hills Critical Zone Observatory — Stream Monitoring Sites

WorldWideView Rust data-source package for `arcgis.779210a646c2.l0`.

ArcGIS FeatureServer layer 'StreamMonitoringSites' from 'Susquehanna Shale Hills Critical Zone Observatory'. Map of Shale Hills and site locations with instrumentation. Also inclues sites along Shavers Creek.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=779210a646c24fceb3bdd9175e70939b
- Service: https://services9.arcgis.com/6EuFgO4fLTqfNOhu/arcgis/rest/services/Susquehanna_Shale_Hills_Critical_Zone_Observatory_WFL1/FeatureServer
- Layer: `StreamMonitoringSites` (`esriGeometryPoint`)
- Owner: `brf11_pennstate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
