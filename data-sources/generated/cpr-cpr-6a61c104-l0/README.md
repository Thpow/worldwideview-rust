# Canadian Pacific Railway

WorldWideView Rust data-source package for `arcgis.6a61c1047ef8.l0`.

ArcGIS FeatureServer layer 'CPR' from 'CPR'. Canadian Pacific Railway

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a61c1047ef8454aa4c94bf60f10a6c4
- Service: https://services.arcgis.com/WwCp9CWUBJDXJO79/arcgis/rest/services/CPR/FeatureServer
- Layer: `CPR` (`esriGeometryPolyline`)
- Owner: `amenzies`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
