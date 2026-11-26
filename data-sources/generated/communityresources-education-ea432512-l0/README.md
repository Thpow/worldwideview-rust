# Community Resources — Education

WorldWideView Rust data-source package for `arcgis.ea43251293d0.l0`.

ArcGIS FeatureServer layer 'Education' from 'CommunityResources'. Community resource guide services

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ea43251293d04e63b1841feea11d1baf
- Service: https://services1.arcgis.com/cRvLdSPAsRupRo7I/arcgis/rest/services/CommunityResources/FeatureServer
- Layer: `Education` (`esriGeometryPoint`)
- Owner: `GISDAY_HACKATHON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
