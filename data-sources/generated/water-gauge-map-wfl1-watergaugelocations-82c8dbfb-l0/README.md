# Water Gauge Map — Water Gauge Locations

WorldWideView Rust data-source package for `arcgis.82c8dbfbe9ea.l0`.

ArcGIS FeatureServer layer 'WaterGaugeLocations' from 'Water Gauge Map_WFL1'. A map showing the rain and river gauges located in and around Midland County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82c8dbfbe9ea4c40bac76f2c850715f3
- Service: https://services6.arcgis.com/9ALftzD3ElQ7KAgT/arcgis/rest/services/Water_Gauge_Map_WFL1/FeatureServer
- Layer: `WaterGaugeLocations` (`esriGeometryPoint`)
- Owner: `nmiller_midlandcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
