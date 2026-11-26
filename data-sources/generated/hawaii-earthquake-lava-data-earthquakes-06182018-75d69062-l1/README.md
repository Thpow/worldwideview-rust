# Hawaii Earthquake & Lava Data

WorldWideView Rust data-source package for `arcgis.75d690620dfd.l1`.

ArcGIS FeatureServer layer 'Earthquakes_06182018' from 'Hawaii Earthquake & Lava Data'. This is a web map containing layers that were used in a demonstration at Esri User Conference 2018. No analysis has been done in this map, but layers used in the analysis are present. Layers were gathered from various sources. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75d690620dfd46b893e65b4548409d52
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Hawaii_Earthquake_Analysis_WFL1/FeatureServer
- Layer: `Earthquakes_06182018` (`esriGeometryPoint`)
- Owner: `shepa135_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
