# Manitoba Drought Monitoring — Drought Monitor

WorldWideView Rust data-source package for `arcgis.cb2f625c8bea.l0`.

ArcGIS FeatureServer layer 'Drought_Monitor' from 'Manitoba Drought Monitoring: River and Lake Conditions'. Feature layer of streamflow and water level monitoring stations used to track drought conditions across Manitoba.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb2f625c8bea4046af7469257b878c0a
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Drought_Monitor/FeatureServer
- Layer: `Drought_Monitor` (`esriGeometryPoint`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
