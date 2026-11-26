# Smoke Coverage — Smoke Forecast

WorldWideView Rust data-source package for `arcgis.e93ae5999eff.l0`.

ArcGIS FeatureServer layer 'Smoke Forecast' from 'Smoke Coverage'. Smoke forecast for the next 48 hours across the Continental United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e93ae5999eff40ab970d81b51f574637
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDGD_SmokeForecast_v1/FeatureServer
- Layer: `Smoke Forecast` (`esriGeometryPolygon`)
- Owner: `dassali_nifc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
