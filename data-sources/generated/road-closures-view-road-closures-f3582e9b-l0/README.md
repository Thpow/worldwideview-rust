# Road Closures (View) — Road Closures

WorldWideView Rust data-source package for `arcgis.f3582e9ba39b.l0`.

ArcGIS FeatureServer layer 'Road Closures' from 'Road Closures (View)'. EOC Road Closures during an Event. This is dynamic data and will be constantly changing during an event. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3582e9ba39b40d29298dee455122f31
- Service: https://services1.arcgis.com/UQRxibT91qYLnH5x/arcgis/rest/services/Road_Closures_(View)/FeatureServer
- Layer: `Road Closures` (`esriGeometryPoint`)
- Owner: `RDCO_EOC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
