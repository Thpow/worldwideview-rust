# PATH — Basegis.PATH Stations

WorldWideView Rust data-source package for `arcgis.124891a6520a.l0`.

ArcGIS FeatureServer layer 'BASEGIS.PATH_STATIONS' from 'PATH'. PATH Rapid Transit Lines and Stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=124891a6520a496caf18a63d65bbc671
- Service: https://services6.arcgis.com/M0t0HPE53pFK525U/arcgis/rest/services/PATH/FeatureServer
- Layer: `BASEGIS.PATH_STATIONS` (`esriGeometryPoint`)
- Owner: `NJT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
