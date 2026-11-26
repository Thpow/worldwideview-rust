# Circulation Infrastructure (Public View) — Trail Mileposts

WorldWideView Rust data-source package for `arcgis.326885df7337.l0`.

ArcGIS FeatureServer layer 'TrailMileposts' from 'Circulation Infrastructure (Public View)'. Miscellaneous circulation infrastructure layers, including trail mileposts, culverts, bridges, and tunnels. Data was collected prior to 2010.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=326885df73374a91b713079d7b9671a4
- Service: https://services5.arcgis.com/4LKAHwqnBooVDUlX/arcgis/rest/services/CirculationInfrastructure/FeatureServer
- Layer: `TrailMileposts` (`esriGeometryPoint`)
- Owner: `Neil.Lasley@parks.wa.gov_wa_stateparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
