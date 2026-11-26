# ACTGOV 2020 Canopy Cover - Percent Cover — ACT Divisions Canopy COVER 2020

WorldWideView Rust data-source package for `arcgis.2eb04c29f971.l0`.

ArcGIS FeatureServer layer 'ACT_DIVISIONS_CANOPY_COVER_2020' from 'ACTGOV 2020 Canopy Cover - Percent Cover'. This layer shows Canopy Cover Map estimates across blocks, divisions and roads of Canberra, Australian Capital Territory, Australia as at 2020. Canopy cover is estimated using LiDAR data at 1m resolution.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2eb04c29f971499aa3aebe4abaa36059
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/ACT_CANOPY_2020/FeatureServer
- Layer: `ACT_DIVISIONS_CANOPY_COVER_2020` (`esriGeometryPolygon`)
- Owner: `environment_ACTGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
