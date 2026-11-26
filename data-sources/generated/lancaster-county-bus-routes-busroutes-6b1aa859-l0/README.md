# Lancaster County Bus Routes

WorldWideView Rust data-source package for `arcgis.6b1aa859dfd9.l0`.

ArcGIS FeatureServer layer 'BusRoutes' from 'Lancaster County Bus Routes'. Red Rose transit bus routes throughout Lancaster County, Pennsylvania

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b1aa859dfd94bd1982b71d7fa8f381b
- Service: https://services1.arcgis.com/2B26wNHYx3IO9pri/arcgis/rest/services/Lancaster_County_Bus_Routes/FeatureServer
- Layer: `BusRoutes` (`esriGeometryPolyline`)
- Owner: `phlbikeco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
