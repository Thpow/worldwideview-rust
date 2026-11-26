# Petroleum Products Pipelines — Petroleum Product Pipelines US EIA

WorldWideView Rust data-source package for `arcgis.c745d9f4b81e.l0`.

ArcGIS FeatureServer layer 'PetroleumProduct_Pipelines_US_EIA' from 'Petroleum Products Pipelines'. This feature layer, utilizing data from the Energy Information Administration, displays major petroleum pipelines in the United States. This layer is checked monthly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c745d9f4b81e42f3a54aee7aaa396975
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Petroleum_Products_Pipelines_1/FeatureServer
- Layer: `PetroleumProduct_Pipelines_US_EIA` (`esriGeometryPolyline`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
