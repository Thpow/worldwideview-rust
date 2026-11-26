# Global Human Settlement - Urban Centres Database — GHS UCDB

WorldWideView Rust data-source package for `arcgis.2344906dc4a0.l0`.

ArcGIS FeatureServer layer 'GHS_UCDB' from 'Global Human Settlement - Urban Centres Database'. Global Human Settlement Layer Urban Centres Database (GHS-UCDB) in 2015 provided by Copernicus – Europe’s eyes on Earth. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2344906dc4a04c748b690b9a92c8446c
- Service: https://services2.arcgis.com/jUpNdisbWqRpMo35/arcgis/rest/services/UCDB/FeatureServer
- Layer: `GHS_UCDB` (`esriGeometryPolygon`)
- Owner: `esri_DE_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
