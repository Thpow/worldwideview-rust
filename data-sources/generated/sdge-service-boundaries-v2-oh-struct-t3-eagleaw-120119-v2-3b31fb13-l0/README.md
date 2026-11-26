# SDGE Service Boundaries

WorldWideView Rust data-source package for `arcgis.3b31fb132d7c.l0`.

ArcGIS FeatureServer layer 'OH_Struct_T3_EAGLEAW_120119_V2' from 'SDGE_Service_Boundaries_V2'. Service boundaries by different organizations and agencies to help guide field crews and scoping.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b31fb132d7c42288b0087774e7e2f19
- Service: https://services7.arcgis.com/E5zuMVauy6ojjjKS/arcgis/rest/services/SDGE_Service_Boundaries_V2/FeatureServer
- Layer: `OH_Struct_T3_EAGLEAW_120119_V2` (`esriGeometryPoint`)
- Owner: `mikesitnik`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
