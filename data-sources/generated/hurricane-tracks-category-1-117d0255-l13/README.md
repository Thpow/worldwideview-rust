# Hurricane Tracks — Category 1

WorldWideView Rust data-source package for `arcgis.117d0255fd80.l13`.

ArcGIS FeatureServer layer 'Category 1' from 'Hurricane Tracks'. The major constraint in improving scientific understanding of the observed trends and variability of tropical cyclone activity has been a lack of accurate, quality controlled best track data for all tropical cyclone basins globally. Recently, the NOAA National Climatic Data Center developed the International Best Track Archive for Climate Stewardsh

- ArcGIS item: https://www.arcgis.com/home/item.html?id=117d0255fd80443a8747a05bb634915a
- Service: https://services6.arcgis.com/Fr1St8uKGFocXUEL/arcgis/rest/services/Hurricane_Tracks/FeatureServer
- Layer: `Category 1` (`esriGeometryPolyline`)
- Owner: `SkidawayGeology`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
