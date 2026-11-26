# launches (public view) — launches

WorldWideView Rust data-source package for `arcgis.74e2d0ab815f.l0`.

ArcGIS FeatureServer layer 'launches' from 'launches (public view)'. This is updated every 15 minutes by an automated Python script; this keeps the Quabbin Boat Program Boat Launch Area (BLA) Monitoring Dashboard up-to-date during fishing season. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=74e2d0ab815f4904a7f160fd5da6877f
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/launches_public_view/FeatureServer
- Layer: `launches` (`esriGeometryPoint`)
- Owner: `DWSP_BLA.management`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
