# Baltimore Core and Edge Forest

WorldWideView Rust data-source package for `arcgis.c1476a91cf43.l6`.

ArcGIS FeatureServer layer 'Baltimore Core and Edge Forest' from 'Baltimore Core and Edge Forest'. This layer displays the core and edge forest patches related to the Urban Forest Patch Viewer app. The layer displays the forests in Baltimore, MD.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c1476a91cf434d7e8316cae9bfe6574b
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Baltimore_Core_and_Edge/FeatureServer
- Layer: `Baltimore Core and Edge Forest` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
