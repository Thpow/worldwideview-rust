# Geological Compilation of the Superior Craton — Faults

WorldWideView Rust data-source package for `arcgis.8cf2b0aabee5.l7`.

ArcGIS FeatureServer layer 'Faults' from 'Geological Compilation of the Superior Craton'. The Superior Compilation is a comprehensive dataset of integrated and standardized geospatial and geological data within the Superior Craton, created at a 1:2,000,000 scale.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8cf2b0aabee54953b6be3a081ae15bb5
- Service: https://services5.arcgis.com/w89HYkciqfy9pv9D/arcgis/rest/services/Geological_Compilation_of_the_Superior/FeatureServer
- Layer: `Faults` (`esriGeometryPolyline`)
- Owner: `ME_bdaniels`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
