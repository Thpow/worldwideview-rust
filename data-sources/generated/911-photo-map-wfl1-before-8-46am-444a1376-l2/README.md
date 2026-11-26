# 911 Photo Map — 46AM

WorldWideView Rust data-source package for `arcgis.444a1376fa93.l2`.

ArcGIS FeatureServer layer 'Before 8:46AM' from '911 Photo Map_WFL1'. Navigate a map displaying photographs and their corresponding locations in New York City, offering a new perspective on the events of the attacks that unfolded on September 11, 2001.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=444a1376fa934dedb9950b9829cc8d24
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
