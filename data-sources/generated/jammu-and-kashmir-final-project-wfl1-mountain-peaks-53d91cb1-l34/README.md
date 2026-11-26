# Jammu and Kashmir Final Project — Mountain Peaks

WorldWideView Rust data-source package for `arcgis.53d91cb11ea2.l34`.

ArcGIS FeatureServer layer 'Mountain Peaks' from 'Jammu and Kashmir Final Project_WFL1'. This map shows the prevalence of terrorist-related violence against civilians in Jammu and Kashmir. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53d91cb11ea2464aab2cefecd1ae0dcf
- Service: https://services3.arcgis.com/iuNbZYJOrAYBrPyC/arcgis/rest/services/Jammu_and_Kashmir_Final_Project_WFL1/FeatureServer
- Layer: `Mountain Peaks` (`esriGeometryPoint`)
- Owner: `usubra01_TuftsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
