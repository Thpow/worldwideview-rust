# Bus Lines of NJ Transit — Basegis.BUS LINE Nopatterns

WorldWideView Rust data-source package for `arcgis.cfcd58218565.l1`.

ArcGIS FeatureServer layer 'BASEGIS.BUS_LINE_NOPATTERNS' from 'Bus Lines of NJ Transit'. Bus routes from the November 2026 service change. Generalized bus routes with operating patterns dissolved into a single record per line number.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cfcd582185654b74b75ef667455a2366
- Service: https://services6.arcgis.com/M0t0HPE53pFK525U/arcgis/rest/services/Bus_Lines_of_NJ_Transit/FeatureServer
- Layer: `BASEGIS.BUS_LINE_NOPATTERNS` (`esriGeometryPolyline`)
- Owner: `NJT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
