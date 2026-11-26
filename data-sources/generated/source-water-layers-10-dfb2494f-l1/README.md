# Source Water Layers

WorldWideView Rust data-source package for `arcgis.dfb2494fb2ac.l1`.

ArcGIS FeatureServer layer '10' from 'Source Water Layers'. Wellhead Protection Area's, includes only travel time, not vulnerability of area. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfb2494fb2ac4d10a26af002c2d91d5d
- Service: https://services3.arcgis.com/pCmV4YWmyIH9CmGq/arcgis/rest/services/SourceWater/FeatureServer
- Layer: `10` (`esriGeometryPolygon`)
- Owner: `gisadmin@orangeville.ca_orangeville`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
