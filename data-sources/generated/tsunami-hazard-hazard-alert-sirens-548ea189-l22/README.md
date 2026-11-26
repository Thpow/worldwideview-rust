# Tsunami Hazard — Hazard Alert Sirens

WorldWideView Rust data-source package for `arcgis.548ea1892294.l22`.

ArcGIS FeatureServer layer 'Hazard Alert Sirens' from 'Tsunami Hazard'. This service provides tsunami data from the Washington Geological Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=548ea1892294408bb6d867937f77f9d7
- Service: https://gis.dnr.wa.gov/site3/rest/services/Geology/Tsunami_Hazard/FeatureServer
- Layer: `Hazard Alert Sirens` (`esriGeometryPoint`)
- Owner: `webdownloads`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
