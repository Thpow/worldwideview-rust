# West Bank Violence January 1, 2023 to present

WorldWideView Rust data-source package for `arcgis.24477919c20c.l0`.

ArcGIS FeatureServer layer '24477919c20c4aa0a4d3b13a13107f26' from 'West Bank Violence January 1, 2023 to present'. Dataset of violent events in the West Bank, based on ACLED data (https://acleddata.com/). Event type reclassification, actor reclassification and geographic provenance by the Beirut Urban Lab. See field descriptions for more details. BUL methodology: https://bit.ly/westbankviolence-analysis. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24477919c20c4aa0a4d3b13a13107f26
- Service: https://services3.arcgis.com/tuNLpt6Wfhd22qmO/arcgis/rest/services/a9f5ba/FeatureServer
- Layer: `24477919c20c4aa0a4d3b13a13107f26` (`esriGeometryPoint`)
- Owner: `hb98_AUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
