# Crime map — Crimes

WorldWideView Rust data-source package for `arcgis.e11ac34c9380.l0`.

ArcGIS FeatureServer layer 'Crimes' from 'Crime map'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e11ac34c9380447d8a62363b60e730a0
- Service: https://services.arcgis.com/V6ZHFr6zdgNZuVG0/arcgis/rest/services/Crime_Map_Demo/FeatureServer
- Layer: `Crimes` (`esriGeometryPoint`)
- Owner: `jsapi_team`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
