# Landmark

WorldWideView Rust data-source package for `arcgis.ee8d7082faed.l0`.

ArcGIS FeatureServer layer 'Landmark' from 'Landmark'. Landmark feature layer containing major ports, chokepoints, and maritime reference locations collected by ReCAAP ISC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee8d7082faed449fb9b190b305bf1f38
- Service: https://services-ap1.arcgis.com/dneckuOoBQJpV4oz/arcgis/rest/services/Landmark/FeatureServer
- Layer: `Landmark` (`esriGeometryPoint`)
- Owner: `recaap_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
