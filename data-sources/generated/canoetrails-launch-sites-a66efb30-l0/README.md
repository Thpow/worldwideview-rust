# CanoeTrails — Launch Sites

WorldWideView Rust data-source package for `arcgis.a66efb301803.l0`.

ArcGIS FeatureServer layer 'Launch Sites' from 'CanoeTrails'. Canoe Trails along Big Sioux River, South Dakota

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a66efb3018034c2f9c4fc262554acccb
- Service: https://services.arcgis.com/jWPBXspaQsJStWX8/arcgis/rest/services/CanoeTrails/FeatureServer
- Layer: `Launch Sites` (`esriGeometryPoint`)
- Owner: `Heather.Berg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
