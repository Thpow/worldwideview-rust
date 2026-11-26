# FENZ Weather Stations (Harvest API) (West Coast)

WorldWideView Rust data-source package for `arcgis.614547a9cff9.l0`.

ArcGIS FeatureServer layer 'harvest_api_latest_1575002136136' from 'FENZ Weather Stations (Harvest API) (West Coast)'. Data automatically updated every 15 minutes via the Harvest API with Python.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=614547a9cff948a895faf379aed2444e
- Service: https://services9.arcgis.com/4YlSovJWtraMCSbj/arcgis/rest/services/harvest_api_latest_1575002136136/FeatureServer
- Layer: `harvest_api_latest_1575002136136` (`esriGeometryPoint`)
- Owner: `wccdem_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
