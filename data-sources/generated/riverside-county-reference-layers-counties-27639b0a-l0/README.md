# Riverside County Reference Layers — Counties

WorldWideView Rust data-source package for `arcgis.27639b0af611.l0`.

ArcGIS FeatureServer layer 'Counties' from 'Riverside County Reference Layers'. Southern California county boundaries and other jurisdictional boundaries including cities, supervisorial districts, communities, zip codes, school districts (Unified, Secondary and Elementary school districts), parks and water areas in Riverside County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27639b0af6114769837e7f5b8643c1b0
- Service: https://services1.arcgis.com/pWmBUdSlVpXStHU6/arcgis/rest/services/COVID19_Homeless_Outreach_Reference_Layer/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `BBalisky@RIVCO.ORG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
