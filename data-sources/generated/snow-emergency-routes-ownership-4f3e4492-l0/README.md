# Snow Emergency Routes — Ownership

WorldWideView Rust data-source package for `arcgis.4f3e4492e36f.l0`.

ArcGIS FeatureServer layer 'Ownership' from 'Snow Emergency Routes'. City of Boston Public Works Department (PWD) snow emergency route/snow emergency no parking. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f3e4492e36f4907bcd307b131afe4a5
- Service: https://services.arcgis.com/sFnw0xNflSi8J0uh/arcgis/rest/services/Ownership/FeatureServer
- Layer: `Ownership` (`esriGeometryPolyline`)
- Owner: `BostonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
