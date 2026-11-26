# Railways Iskandar Malaysia — Stations

WorldWideView Rust data-source package for `arcgis.bba953197b66.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Railways_IskandarMalaysia'. This map shows railways in and around Iskandar Malaysia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bba953197b664f44aea8c7e6609381e3
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/Railways_IskandarMalaysia/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `UOdocent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
