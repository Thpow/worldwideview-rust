# Boundaries — RPD Parks

WorldWideView Rust data-source package for `arcgis.a6772ec7d1f2.l0`.

ArcGIS FeatureServer layer 'RPD Parks' from 'Boundaries'. Supervisor Districts, Parks, Open Space, County Boundaries and SF Zip codes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a6772ec7d1f243b69e81982a15c8a02c
- Service: https://services.arcgis.com/Zs2aNLFN00jrS4gG/arcgis/rest/services/Boundaries/FeatureServer
- Layer: `RPD Parks` (`esriGeometryPolygon`)
- Owner: `nancy.milholland_sfdem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
