# Ambient Air Quality Monitors of New Jersey — Air Monitoring Stations

WorldWideView Rust data-source package for `arcgis.cb09180fc5af.l18`.

ArcGIS FeatureServer layer 'Air Monitoring Stations' from 'Ambient Air Quality Monitors of New Jersey'. The ambient pollutant data is collected and analyzed to verify that the pollutants are in compliance with the National Ambient Air Quality Standards. The public is notified in those cases where pollutants exceed accepted levels according to the quality standards.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb09180fc5af4f309531eb1320f0ac75
- Service: https://services1.arcgis.com/QWdNfRs7lkPq4g4Q/arcgis/rest/services/Air_Monitoring_Stations/FeatureServer
- Layer: `Air Monitoring Stations` (`esriGeometryPoint`)
- Owner: `NJDEPBGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
