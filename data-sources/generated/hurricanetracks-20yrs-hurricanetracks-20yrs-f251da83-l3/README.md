# Hurricane Tracks 20yrs

WorldWideView Rust data-source package for `arcgis.f251da83c466.l3`.

ArcGIS FeatureServer layer 'HurricaneTracks_20yrs' from 'HurricaneTracks_20yrs'. The major constraint in improving scientific understanding of the observed trends and variability of tropical cyclone activity has been a lack of accurate, quality controlled best track data for all tropical cyclone basins globally.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f251da83c466415e8895b06b36aaea4c
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/HurricaneTracks_20yrs/FeatureServer
- Layer: `HurricaneTracks_20yrs` (`esriGeometryPolyline`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
