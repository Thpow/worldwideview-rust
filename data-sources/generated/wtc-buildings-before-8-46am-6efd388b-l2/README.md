# WTC Buildings — 46AM

WorldWideView Rust data-source package for `arcgis.6efd388b94da.l2`.

ArcGIS FeatureServer layer 'Before 8:46AM' from 'WTC Buildings'. Navigate a map displaying photographs and their corresponding locations in New York City, offering a new perspective on the events of the attacks that unfolded on September 11, 2001.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6efd388b94da4532a98ff8f89ca06645
- Service: https://services5.arcgis.com/TXlBstKeKohAz32a/arcgis/rest/services/911_Photo_Map_WFL1/FeatureServer
- Layer: `Before 8:46AM` (`esriGeometryPoint`)
- Owner: `archdisk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
