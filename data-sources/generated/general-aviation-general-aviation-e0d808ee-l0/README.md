# General Aviation

WorldWideView Rust data-source package for `arcgis.e0d808ee0886.l0`.

ArcGIS FeatureServer layer 'General_Aviation' from 'General_Aviation'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0d808ee0886490cbd71ad1c781ef515
- Service: https://services.arcgis.com/QfbRRp0IPBIPWr1v/arcgis/rest/services/General_Aviation/FeatureServer
- Layer: `General_Aviation` (`esriGeometryPoint`)
- Owner: `ntsb_safety_research`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
