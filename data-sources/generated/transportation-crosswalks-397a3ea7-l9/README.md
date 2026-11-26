# Transportation — Crosswalks

WorldWideView Rust data-source package for `arcgis.397a3ea7b676.l9`.

ArcGIS FeatureServer layer 'Crosswalks' from 'Transportation'. This service contains Street Centerlines, Railroad Centerlines and Bike Routes and various other transportation layers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=397a3ea7b6764de7a0a3fa08fb41f51d
- Service: https://maps-apis.carync.gov/server/rest/services/Transportation/Transportation/FeatureServer
- Layer: `Crosswalks` (`esriGeometryPoint`)
- Owner: `townofcary_carync`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
