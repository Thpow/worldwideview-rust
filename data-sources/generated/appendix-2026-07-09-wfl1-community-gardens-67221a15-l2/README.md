# Community Gardens

WorldWideView Rust data-source package for `arcgis.67221a153c3b.l2`.

ArcGIS FeatureServer layer 'Community Gardens' from 'Appendix 2026_07_09_WFL1'. Appendix layers for Portland's Plan 2040 (as of July 9, 2026)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67221a153c3b409082b7718e0439af89
- Service: https://services1.arcgis.com/Z84SVYy1QoXoOXkk/arcgis/rest/services/Appendix_2026_07_09_WFL1/FeatureServer
- Layer: `Community Gardens` (`esriGeometryPoint`)
- Owner: `zpowell_PortlandME`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
