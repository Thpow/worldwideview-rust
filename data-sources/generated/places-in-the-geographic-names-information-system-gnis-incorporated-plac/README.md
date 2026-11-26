# Places in the Geographic Names Information System (GNIS) — Incorporated Places Civil

WorldWideView Rust data-source package for `arcgis.f608ceffa9e1.l0`.

ArcGIS FeatureServer layer 'Incorporated Places Civil' from 'Places in the Geographic Names Information System (GNIS)'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Geological Survey, displays places from the Geographic Names Information System (GNIS). This layer is checked weekly for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f608ceffa9e142c08b7b72653f7ceeb0
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Geonames_Places_Points_v1/FeatureServer
- Layer: `Incorporated Places Civil` (`esriGeometryMultipoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
