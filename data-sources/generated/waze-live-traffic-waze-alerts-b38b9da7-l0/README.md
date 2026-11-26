# Waze Live Traffic — waze alerts

WorldWideView Rust data-source package for `arcgis.b38b9da7a3d9.l0`.

ArcGIS FeatureServer layer 'waze_alerts' from 'Waze_Live_Traffic'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b38b9da7a3d940d1b73611bd1e84004b
- Service: https://services9.arcgis.com/dEM0v3itWrU2mnNn/arcgis/rest/services/Waze_Live_Traffic/FeatureServer
- Layer: `waze_alerts` (`esriGeometryPoint`)
- Owner: `nfink_West_ChesterGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
