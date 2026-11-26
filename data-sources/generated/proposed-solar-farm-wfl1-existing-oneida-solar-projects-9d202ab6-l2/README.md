# Proposed Solar Farm — existing oneida solar projects

WorldWideView Rust data-source package for `arcgis.9d202ab65792.l2`.

ArcGIS FeatureServer layer 'existing oneida solar projects' from 'Proposed Solar Farm_WFL1'. This is a proposed location for a new solar farm. This farm is located on Old River Rd Ns Marcy, NY 13403. The land type is herbaceous. This parcel is 380 acres.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d202ab657924bc9963ed0413d34d51d
- Service: https://services2.arcgis.com/LNyGjxxQBXWW0vo0/arcgis/rest/services/Proposed_Solar_Farm_WFL1/FeatureServer
- Layer: `existing oneida solar projects` (`esriGeometryPoint`)
- Owner: `moejones_CU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
