# Stream Gauge Locations

WorldWideView Rust data-source package for `arcgis.9d8359b17833.l0`.

ArcGIS FeatureServer layer 'StreamGaugeLocations' from 'StreamGaugeLocations'. Potential Locations for Stream Gauges in Yankton

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d8359b178334127a1b0410459f07403
- Service: https://services3.arcgis.com/aVepqWph7Jkj1aWl/arcgis/rest/services/StreamGaugeLocations/FeatureServer
- Layer: `StreamGaugeLocations` (`esriGeometryPoint`)
- Owner: `KSternhagen@cityofyankton.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
