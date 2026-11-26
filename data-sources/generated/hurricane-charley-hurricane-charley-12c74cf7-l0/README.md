# Hurricane Charley

WorldWideView Rust data-source package for `arcgis.12c74cf7533a.l0`.

ArcGIS FeatureServer layer 'Hurricane_Charley' from 'Hurricane Charley'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12c74cf7533a45189e6307314b8b758a
- Service: https://services2.arcgis.com/fwC5h1qdAfuCSfet/arcgis/rest/services/Hurricane_Charley/FeatureServer
- Layer: `Hurricane_Charley` (`esriGeometryPoint`)
- Owner: `KUAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
