# Recreation Structures — Campgrounds

WorldWideView Rust data-source package for `arcgis.95cbb2dfda7e.l0`.

ArcGIS FeatureServer layer 'Campgrounds' from 'Recreation Structures'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Geological Survey, displays recreation structures in the U.S. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95cbb2dfda7e4cfdb6eb7a26a36a710b
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Structures_Recreation_v1/FeatureServer
- Layer: `Campgrounds` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
