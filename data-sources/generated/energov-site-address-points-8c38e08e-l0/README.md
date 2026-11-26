# Energov — Site Address Points

WorldWideView Rust data-source package for `arcgis.8c38e08e1a29.l0`.

ArcGIS FeatureServer layer 'Site Address Points' from 'Energov'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c38e08e1a294998a36eb5b2b9f10c3c
- Service: https://services7.arcgis.com/Q1ummDfB2x5H3vGe/arcgis/rest/services/Energov/FeatureServer
- Layer: `Site Address Points` (`esriGeometryPoint`)
- Owner: `farallon_danvilleca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
