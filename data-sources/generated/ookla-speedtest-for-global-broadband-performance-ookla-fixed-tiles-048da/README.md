# Ookla Speedtest for Global Broadband Performance — Ookla Fixed Tiles

WorldWideView Rust data-source package for `arcgis.048da3d1818b.l0`.

ArcGIS FeatureServer layer 'Ookla_Fixed_Tiles' from 'Ookla Speedtest for Global Broadband Performance'. This dataset provides global fixed broadband and mobile (cellular) network performance metrics in zoom level 16 web mercator tiles (approximately 610.8 meters by 610.8 meters at the equator). Data is projected in EPSG:4326. Download speed, upload speed, and latency are collected via the Speedtest by Ookla applications for Android and iOS and averag

- ArcGIS item: https://www.arcgis.com/home/item.html?id=048da3d1818b4d0b95ec526b9e642719
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Speedtest_by_Ookla_Global_Fixed_and_Mobile_Network_Performance_Map_Tiles/FeatureServer
- Layer: `Ookla_Fixed_Tiles` (`esriGeometryPolygon`)
- Owner: `pryan_LivingAtlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
