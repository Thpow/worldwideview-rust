# NWS 48 hour Smoke Forecast

WorldWideView Rust data-source package for `arcgis.8a84ff77838d.l0`.

ArcGIS FeatureServer layer 'Smoke Forecast' from 'NWS 48 hour Smoke Forecast'. Smoke forecast for the next 48 hours across the Continental United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a84ff77838d46629cd3fa4fc5bb9ff8
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDGD_SmokeForecast_v1/FeatureServer
- Layer: `Smoke Forecast` (`esriGeometryPolygon`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
