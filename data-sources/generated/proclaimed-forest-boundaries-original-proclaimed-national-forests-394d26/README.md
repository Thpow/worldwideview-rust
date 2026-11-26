# Proclaimed Forest Boundaries — Original Proclaimed National Forests

WorldWideView Rust data-source package for `arcgis.394d26a0dc68.l0`.

ArcGIS FeatureServer layer 'Original_Proclaimed_National_Forests' from 'Proclaimed Forest Boundaries'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Forest Service (USFS), displays proclaimed forest boundaries in the United States. This layer is checked weekly for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=394d26a0dc684c4c8347afd002f63b70
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/EDW_ProclaimedForestBoundaries_v1/FeatureServer
- Layer: `Original_Proclaimed_National_Forests` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
