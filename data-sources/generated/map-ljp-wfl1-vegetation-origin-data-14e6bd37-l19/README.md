# Map ljp — vegetation origin data

WorldWideView Rust data-source package for `arcgis.14e6bd370dbd.l19`.

ArcGIS FeatureServer layer 'vegetation_origin_data' from 'Map_ljp_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14e6bd370dbd41bd850bdc17f0aff5ec
- Service: https://services4.arcgis.com/jim2f7B8UyqRDApI/arcgis/rest/services/Map_ljp_WFL1/FeatureServer
- Layer: `vegetation_origin_data` (`esriGeometryPoint`)
- Owner: `transfer_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
