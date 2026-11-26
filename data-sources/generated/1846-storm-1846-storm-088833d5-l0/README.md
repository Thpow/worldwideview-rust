# 1846 Storm

WorldWideView Rust data-source package for `arcgis.088833d5b823.l0`.

ArcGIS FeatureServer layer '1846_Storm' from '1846_Storm'. Possible track of the 1846 Hurricane which impacted the Florida Keys.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=088833d5b82349a982b2ba4b8c2e3a02
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/1846_Storm/FeatureServer
- Layer: `1846_Storm` (`esriGeometryPolyline`)
- Owner: `NWS.KEY_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
