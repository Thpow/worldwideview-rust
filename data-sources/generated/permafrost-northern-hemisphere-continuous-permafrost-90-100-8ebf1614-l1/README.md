# Permafrost (Northern Hemisphere) — Continuous Permafrost (90-100%)

WorldWideView Rust data-source package for `arcgis.8ebf16146eed.l1`.

ArcGIS FeatureServer layer 'Continuous Permafrost (90-100%)' from 'Permafrost (Northern Hemisphere)'. Permafrost is ground, any type, that has been frozen for at least two consecutive years. This global dataset was created by the International Permafrost Association and the National Snow and Ice Data Center by compiling maps published over approximately 50 years and standardizing them. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ebf16146eed41f2b4c6255a4602e293
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Permafrost/FeatureServer
- Layer: `Continuous Permafrost (90-100%)` (`esriGeometryPolygon`)
- Owner: `mm.sappleton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
