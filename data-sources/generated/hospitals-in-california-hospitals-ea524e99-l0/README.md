# Hospitals in California — Hospitals

WorldWideView Rust data-source package for `arcgis.ea524e990edf.l0`.

ArcGIS FeatureServer layer 'Hospitals' from 'Hospitals in California'. This feature class/shapefile contains locations of Hospitals for California with a status of OPEN. The dataset only includes hospital facilities based on data acquired from state departments or federal sources which has been referenced in the SOURCE field. Hospital facilities which do not occur in these sources will be not present in the database. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea524e990edf40a89b7a71dd303789bf
- Service: https://services9.arcgis.com/mt4kvYhNXSa5AqLG/arcgis/rest/services/Hospitals_in_California/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `crcdata@ou.ad3.ucdavis.edu_ucdavis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
