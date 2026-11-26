# CCWP Water Quantity Monitoring

WorldWideView Rust data-source package for `arcgis.a9d005c72bc6.l4`.

ArcGIS FeatureServer layer 'CCWP_WaterQuantityMonitoring' from 'CCWP_WaterQuantityMonitoring'. The location of stations and gauges that asses water quantity within the Carruthers Creek Watershed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9d005c72bc644148eb005ca1be695b9
- Service: https://services1.arcgis.com/d0ZCwU7eGKVeNiEE/arcgis/rest/services/CCWP_WaterQuantityMonitoring/FeatureServer
- Layer: `CCWP_WaterQuantityMonitoring` (`esriGeometryPoint`)
- Owner: `trca_d.macleod`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
