# Washington State Broadband Survey Data

WorldWideView Rust data-source package for `arcgis.b595a9bbd54a.l0`.

ArcGIS FeatureServer layer 'Survey Data' from 'Washington State Broadband Survey Data'. Washington State Broadband Survey Data with upload and download speeds of participants and other spatial information by survey location.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b595a9bbd54a453e8174e5f6a1d45e9a
- Service: https://services6.arcgis.com/tboeqGwETr5ppr5Q/arcgis/rest/services/07302020/FeatureServer
- Layer: `Survey Data` (`esriGeometryPoint`)
- Owner: `jason.henderson@commerce.wa.gov_WACommerce`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
