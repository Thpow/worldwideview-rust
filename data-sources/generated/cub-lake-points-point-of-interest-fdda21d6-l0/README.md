# Cub Lake Points — Point of interest

WorldWideView Rust data-source package for `arcgis.fdda21d63d54.l0`.

ArcGIS FeatureServer layer 'Point of interest' from 'Cub Lake Points'. This layer displays points of interest along a trail in Rocky Mountain National Park, Colorado, USA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fdda21d63d5442ffb955a217c5c28d5d
- Service: https://services.arcgis.com/ue9rwulIoeLEI9bj/arcgis/rest/services/Cub_Lake_Points/FeatureServer
- Layer: `Point of interest` (`esriGeometryPoint`)
- Owner: `EsriTrainingSvc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
