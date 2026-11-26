# rains 48 event out — rains 48 event out polygons

WorldWideView Rust data-source package for `arcgis.082531adff7d.l0`.

ArcGIS FeatureServer layer 'rains_48_event_out_polygons' from 'rains_48_event_out'. This layer displays accumulated rainfall forecasts for the next 48 hours across the Dominican Republic, derived from the NOAA GFS model. It provides pixel-based estimates of precipitation in millimeters, allowing for the identification of areas at risk of heavy rainfall. This data supports impact analysis by highlighting municipalities where projec

- ArcGIS item: https://www.arcgis.com/home/item.html?id=082531adff7d45d382d6babd9eb81d02
- Service: https://services3.arcgis.com/t6lYS2Pmd8iVx1fy/arcgis/rest/services/rains_48_event_out/FeatureServer
- Layer: `rains_48_event_out_polygons` (`esriGeometryPolygon`)
- Owner: `eilhard.molina_unwfp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
