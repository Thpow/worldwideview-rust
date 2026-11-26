# Hurricane Tracks 2011 season

WorldWideView Rust data-source package for `arcgis.58273636a0a7.l2`.

ArcGIS FeatureServer layer 'HurricaneTracks_2011_season' from 'HurricaneTracks_2011_season'. The major constraint in improving scientific understanding of the observed trends and variability of tropical cyclone activity has been a lack of accurate, quality controlled best track data for all tropical cyclone basins globally.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58273636a0a74e9caadf7e91d32876c7
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/HurricaneTracks_2011_season/FeatureServer
- Layer: `HurricaneTracks_2011_season` (`esriGeometryPolyline`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
