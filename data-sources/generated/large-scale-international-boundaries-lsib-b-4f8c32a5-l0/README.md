# Large Scale International Boundaries — LSIB B

WorldWideView Rust data-source package for `arcgis.4f8c32a52cb9.l0`.

ArcGIS FeatureServer layer 'LSIB_B' from 'Large Scale International Boundaries'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the Department of State, displays Large Scale International Boundaries approved for U.S. Government use. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f8c32a52cb94a7aad2bf5d7e7d12814
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/ngda_intb_v1/FeatureServer
- Layer: `LSIB_B` (`esriGeometryPolyline`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
