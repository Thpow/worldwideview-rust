# Nigeria GTD Incidents

WorldWideView Rust data-source package for `arcgis.7063f669e12a.l0`.

ArcGIS FeatureServer layer 'Nigeria_Incidents_2014_Through_2017' from 'Nigeria_GTD_Incidents'. This feature service contains states with terrorism incident data from 2014 through 2017. The data was collected from the Global Terrorism Database which is managed by the National Consortium for the Study of Terrorism and Respon

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7063f669e12a4b31a854e6ecc189fdc8
- Service: https://services6.arcgis.com/zrfBCBSF16AZFPv0/arcgis/rest/services/Nigeria_GTD_Incidents/FeatureServer
- Layer: `Nigeria_Incidents_2014_Through_2017` (`esriGeometryPolygon`)
- Owner: `khess_Maps4Stats`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
