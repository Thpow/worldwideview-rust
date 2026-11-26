# National Weather Service Smoke Forecast (Thomas.Hayashi@cdph.ca.gov Cdphdata)

WorldWideView Rust data-source package for `arcgis.b1ca39dc9fcc.l0`.

ArcGIS FeatureServer layer 'Smoke Forecast' from 'National Weather Service Smoke Forecast'. A component of the California Wildfire Smoke and Air Pollution Health Burden Mapping Dashboard

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1ca39dc9fcc4ad384849ab93ea8deb8
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDGD_SmokeForecast_v1/FeatureServer
- Layer: `Smoke Forecast` (`esriGeometryPolygon`)
- Owner: `Thomas.Hayashi@cdph.ca.gov_CDPHDATA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
