# COVID LACounty — Hospital Beds

WorldWideView Rust data-source package for `arcgis.0ef13e272706.l0`.

ArcGIS FeatureServer layer 'HospitalBeds' from 'COVID_LACounty'. COVID-19 LA County Cases by Community 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0ef13e27270641e28d514ed1bc7478a1
- Service: https://services6.arcgis.com/4XnW0LugjJEsZM3v/arcgis/rest/services/COVID_LACounty/FeatureServer
- Layer: `HospitalBeds` (`esriGeometryPoint`)
- Owner: `cgst_csungis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
