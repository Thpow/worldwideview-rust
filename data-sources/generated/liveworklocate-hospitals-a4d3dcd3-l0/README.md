# Live Work Locate — Hospitals

WorldWideView Rust data-source package for `arcgis.a4d3dcd38aba.l0`.

ArcGIS FeatureServer layer 'Hospitals' from 'LiveWorkLocate'. This map includes amentities or services that would influence an individual or business to live, work, or locate a business within a given community.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4d3dcd38aba47bc888bda623caa7afe
- Service: https://services6.arcgis.com/Pu6Fai10JE2L2xUd/arcgis/rest/services/LiveWorkLocate/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `LocalGovTryItLive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
