# Major Ukrainian Railroads — Major Railroads

WorldWideView Rust data-source package for `arcgis.7b3f64c88b89.l200`.

ArcGIS FeatureServer layer 'Major Railroads' from 'Major Ukrainian Railroads'. Major Ukrainian railroads taken from OSM data. Removed some smaller railroads for better legibility / aesthetic quality near Donetsk and Luhansk. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7b3f64c88b894b40a5b7059792d7d824
- Service: https://services5.arcgis.com/SaBe5HMtmnbqSWlu/arcgis/rest/services/Major_Ukrainian_Railroads/FeatureServer
- Layer: `Major Railroads` (`esriGeometryPolyline`)
- Owner: `gbarros_understandingwar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
