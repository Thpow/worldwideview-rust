# Prairie Dog Creek Watershed 2

WorldWideView Rust data-source package for `arcgis.401ede36822b.l0`.

ArcGIS FeatureServer layer 'USGS Gage #06848500' from 'Prairie Dog Creek Watershed 2_WFL1'. A map of the Prairie Dog Creek Watershed developed for the a TP TMDL in 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=401ede36822b4ebebe92e11a94c2983f
- Service: https://services9.arcgis.com/Q6wTdPdCh608iNrJ/arcgis/rest/services/Prairie_Dog_Creek_Watershed_2_WFL1/FeatureServer
- Layer: `USGS Gage #06848500` (`esriGeometryPoint`)
- Owner: `ryan.brice.kdhe`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
