# Coastal Protection — Exposure Index

WorldWideView Rust data-source package for `arcgis.a57f6d9f88cd.l0`.

ArcGIS FeatureServer layer 'Exposure Index' from 'Coastal Protection'. This model estimates the relative value of coral reefs within Seychelles Marine Protected Areas to protect shorelines and people.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a57f6d9f88cd49afbf941fee89ce4d56
- Service: https://services.arcgis.com/F7DSX1DSNSiWmOqh/arcgis/rest/services/Seychelles_ES_Coastal_Protection_Model_FINAL_20210421/FeatureServer
- Layer: `Exposure Index` (`esriGeometryPoint`)
- Owner: `kathryn.longley_wood@tnc.org_TNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
