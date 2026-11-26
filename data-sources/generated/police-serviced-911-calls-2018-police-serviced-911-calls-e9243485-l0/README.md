# Police Serviced 911 Calls 2018 — police serviced 911 calls

WorldWideView Rust data-source package for `arcgis.e9243485b525.l0`.

ArcGIS FeatureServer layer 'police_serviced_911_calls' from 'Police Serviced 911 Calls 2018'. 911 emergency calls for service responded to by the Detroit Police Department in the City of Detroit for 2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9243485b5254b4d9e177bc1a9e0eed4
- Service: https://services2.arcgis.com/qvkbeam7Wirps6zC/arcgis/rest/services/Police_Serviced_911_Calls_2018_View/FeatureServer
- Layer: `police_serviced_911_calls` (`esriGeometryPoint`)
- Owner: `topsoil.integration_detroitmi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
