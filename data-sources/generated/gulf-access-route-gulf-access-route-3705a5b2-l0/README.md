# Gulf Access Route

WorldWideView Rust data-source package for `arcgis.3705a5b294ce.l0`.

ArcGIS FeatureServer layer 'GULF_ACCESS_ROUTE' from 'Gulf Access Route'. This data is a subset of the National Waterway Network data. The NWW data is a geographic database of navigable waterways in and around the United States, for analytical studies of waterway performance, for compiling commodity flow statistics, and for mapping purposes. This subset was created to depict the Gulf Access Waterway system along the Gulf

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3705a5b294ce4ec7989a6f7d8d2614be
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/Gulf_Access_Route/FeatureServer
- Layer: `GULF_ACCESS_ROUTE` (`esriGeometryPolyline`)
- Owner: `coatsl@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
