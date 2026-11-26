# Final One — Oregon Orgs

WorldWideView Rust data-source package for `arcgis.c8dfc40e1189.l0`.

ArcGIS FeatureServer layer 'Oregon_Orgs' from 'Final One_WFL1'. Regions required for reference numbers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8dfc40e1189433a9dbc0cfd6206963b
- Service: https://services5.arcgis.com/W1uyphp8h2tna3qJ/arcgis/rest/services/Final_One_WFL1/FeatureServer
- Layer: `Oregon_Orgs` (`esriGeometryMultipoint`)
- Owner: `tbrereto_UO_online`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
