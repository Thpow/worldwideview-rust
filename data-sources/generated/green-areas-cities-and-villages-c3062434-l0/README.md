# Green Areas — Cities and Villages

WorldWideView Rust data-source package for `arcgis.c30624341199.l0`.

ArcGIS FeatureServer layer 'Cities and Villages' from 'Green_Areas'. Green Areas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3062434119947e48abc515142aa19fe
- Service: https://services9.arcgis.com/35noZiiZeSuYlpr5/arcgis/rest/services/Green_Areas/FeatureServer
- Layer: `Cities and Villages` (`esriGeometryPoint`)
- Owner: `SuNaR_EWS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
