# PGH Webmap DataLayers — Air Quality

WorldWideView Rust data-source package for `arcgis.ba7d0020aaa8.l0`.

ArcGIS FeatureServer layer 'Air Quality' from 'PGH_Webmap_DataLayers'. Final data package for Phase 1 of Interface Studio's project for the Pittsburgh Park Conservency, 2017-2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ba7d0020aaa84ff293510e20e8571343
- Service: https://services7.arcgis.com/wI2OpgROmXYHVNiB/arcgis/rest/services/PGH_Webmap_DataLayers/FeatureServer
- Layer: `Air Quality` (`esriGeometryPolygon`)
- Owner: `spage16`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
