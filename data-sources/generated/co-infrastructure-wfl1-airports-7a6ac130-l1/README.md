# CO Infrastructure — Airports

WorldWideView Rust data-source package for `arcgis.7a6ac130e88c.l1`.

ArcGIS FeatureServer layer 'Airports' from 'CO Infrastructure_WFL1'. Infrastructure map of Coloradp, showing major roads, railways, airports, & power facilities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a6ac130e88c4c2bb922eb5e2eaeccb1
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/CO_Infrastructure_WFL1/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `FEMA_Region8_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
