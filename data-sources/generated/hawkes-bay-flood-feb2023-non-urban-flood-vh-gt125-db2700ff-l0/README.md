# Hawkes Bay Flood Feb2023 — non urban flood VH gt125

WorldWideView Rust data-source package for `arcgis.db2700ffd80a.l0`.

ArcGIS FeatureServer layer 'non_urban_flood_VH_gt125' from 'Hawkes Bay Flood Feb2023'. Flood estimates prepared by Dragonfly Data Science using imagery collected by the European Space Agency's Copernicus Sentinel-1 mission at 8:07 pm on Tuesday 14 February. Note the analysis area does not include Wairoa.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db2700ffd80a49318b68e48b2e0a6ac5
- Service: https://services.arcgis.com/X6pbMkffRhVOzZha/arcgis/rest/services/Hawkes_Bay_Flood_Feb2023/FeatureServer
- Layer: `non_urban_flood_VH_gt125` (`esriGeometryPolygon`)
- Owner: `EvanYates`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
