# UT Infrastructure — Airports

WorldWideView Rust data-source package for `arcgis.4f43494ab0ad.l0`.

ArcGIS FeatureServer layer 'Airports' from 'UT Infrastructure_WFL1'. Infrastructure map of Utah, showing major roads, railways, airports, & power facilities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f43494ab0ad47cd9425d00a29d7d55a
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/UT_Infrastructure_WFL1/FeatureServer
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
