# Street Network — Street Networks

WorldWideView Rust data-source package for `arcgis.09ee3f5b7ac2.l0`.

ArcGIS FeatureServer layer 'Street Networks' from 'Street Network'. This map illustrates the street network layout of across Guyana. The roads are categorized using various ISO classifications, and the data has been compiled from multiple sources, including GuyNodes, governmental ministries, GIS systems, GPS data, and satellite imagery.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=09ee3f5b7ac24b09b425b41e3315cd01
- Service: https://services5.arcgis.com/Rh3p6jlaIKVa2VfP/arcgis/rest/services/Street_Networks/FeatureServer
- Layer: `Street Networks` (`esriGeometryPolyline`)
- Owner: `lesam_GeoGuyana`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
