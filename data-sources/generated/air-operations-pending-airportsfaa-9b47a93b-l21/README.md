# Air Operations — Pending AirportsFAA

WorldWideView Rust data-source package for `arcgis.9b47a93b8e5f.l21`.

ArcGIS FeatureServer layer 'Pending_AirportsFAA' from 'Air Operations'. Potential Helicopter Landing Site Buffer, FAA pending airports and airzones clipped to Hillsborough County. Data published for the Air Operations webmap.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b47a93b8e5f4c2ea8bc59ae224ddb4a
- Service: https://services.arcgis.com/apTfC6SUmnNfnxuF/arcgis/rest/services/Air_Operations/FeatureServer
- Layer: `Pending_AirportsFAA` (`esriGeometryPoint`)
- Owner: `ingrid.jourgensen.hc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
