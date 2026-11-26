# Sporting Event automated Monitoring System (SEAMS)

WorldWideView Rust data-source package for `arcgis.9f246af52c40.l0`.

ArcGIS FeatureServer layer 'SEAMS' from 'Sporting Event automated Monitoring System (SEAMS)'. SEAMS provides near real-time Temporary Flight Restrictions (TFR), before, during and after sporting events in the United States of America.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9f246af52c4049b99b50a2b97e2e5b2c
- Service: https://services1.arcgis.com/n4Ot9Qz0t5espY4s/arcgis/rest/services/SEAMS_Production_View/FeatureServer
- Layer: `SEAMS` (`esriGeometryPolygon`)
- Owner: `ryan.glass_faasysops`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
