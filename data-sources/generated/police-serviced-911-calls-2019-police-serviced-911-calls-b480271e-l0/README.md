# Police Serviced 911 Calls 2019 — police serviced 911 calls

WorldWideView Rust data-source package for `arcgis.b480271e6809.l0`.

ArcGIS FeatureServer layer 'police_serviced_911_calls' from 'Police Serviced 911 Calls 2019'. 911 emergency calls for service responded to by the Detroit Police Department in the City of Detroit for 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b480271e68094289905a9b07e470b2d1
- Service: https://services2.arcgis.com/qvkbeam7Wirps6zC/arcgis/rest/services/Police_Serviced_911_Calls_2019_View/FeatureServer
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
