# Environmental Justice Areas — EJ 2020 Final BG

WorldWideView Rust data-source package for `arcgis.bd8e95f309f5.l0`.

ArcGIS FeatureServer layer 'EJ_2020_Final_BG' from 'Environmental Justice Areas'. Environmental Justice areas as of 2020. Created with various factors related to environmental impact of the Sacramento region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd8e95f309f54ea5b9a50f159b941c81
- Service: https://services6.arcgis.com/YBp5dUuxCMd8W1EI/arcgis/rest/services/2020_LIHM/FeatureServer
- Layer: `EJ_2020_Final_BG` (`esriGeometryPolygon`)
- Owner: `SACOG_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
