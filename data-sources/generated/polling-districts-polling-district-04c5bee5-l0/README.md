# Polling Districts — Polling District

WorldWideView Rust data-source package for `arcgis.04c5bee564f8.l0`.

ArcGIS FeatureServer layer 'Polling District' from 'Polling Districts'. A geographic area that represents municipal electoral districts from 2024 to 2028. Boundaries are established by the UARB (Nova Scotia Utility and Review Board)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04c5bee564f84b4a8f1c8dd305896079
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/PollingDistrict/FeatureServer
- Layer: `Polling District` (`esriGeometryPolygon`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
