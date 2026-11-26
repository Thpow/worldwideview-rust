# Pierce Transit Bus Routes — 101 Gig Harbor Trolley

WorldWideView Rust data-source package for `arcgis.e9996e030798.l0`.

ArcGIS FeatureServer layer '101 Gig Harbor Trolley' from 'Pierce Transit Bus Routes'. Pierce Transit Bus Routes in Pierce County, WA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9996e03079848119a799828af248456
- Service: https://services2.arcgis.com/fBDXdj7Zh91YF2mv/arcgis/rest/services/Bus_Routes_June_2018/FeatureServer
- Layer: `101 Gig Harbor Trolley` (`esriGeometryPolyline`)
- Owner: `PC_IPC2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
