# 3D hiking map of Zermatt — railway

WorldWideView Rust data-source package for `arcgis.ee85687ec984.l0`.

ArcGIS FeatureServer layer 'railway' from '3D hiking map of Zermatt: paths, cable and railway lines'. Zermatt hiking paths, cable cars and railway feature layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee85687ec9844be3930696d7f99ceb62
- Service: https://services.arcgis.com/V6ZHFr6zdgNZuVG0/arcgis/rest/services/Zermatt_hiking_cable_rail/FeatureServer
- Layer: `railway` (`esriGeometryPolyline`)
- Owner: `jsapi_team`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
