# Bus Routes

WorldWideView Rust data-source package for `arcgis.4c4e92b1b357.l1`.

ArcGIS FeatureServer layer 'Bus Routes' from 'Bus Routes'. Pierce Transit Bus Routes including Gig Harbor Trolley. Updated June 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c4e92b1b357465fba1f507ac8d0f967
- Service: https://services2.arcgis.com/fBDXdj7Zh91YF2mv/arcgis/rest/services/Bus_Routes/FeatureServer
- Layer: `Bus Routes` (`esriGeometryPolyline`)
- Owner: `benns_piercetransit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
