# COVID19 pharmacy vaccine locations

WorldWideView Rust data-source package for `arcgis.453313611275.l0`.

ArcGIS FeatureServer layer 'Covid_19_vaccine_pharmacy_ON_2022_01_22' from 'COVID19 pharmacy vaccine locations'. This layer shows the pharmacy locations in Ontario where eligible residents can get COVID-19 vaccines. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=453313611275420d9db68c71b86e08eb
- Service: https://services6.arcgis.com/8re8zVMbPpUvIikO/arcgis/rest/services/COVID19_pharmacy_vaccine_locations/FeatureServer
- Layer: `Covid_19_vaccine_pharmacy_ON_2022_01_22` (`esriGeometryPoint`)
- Owner: `LeddyADC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
