# Oregon Wildfires — Current Incidents

WorldWideView Rust data-source package for `arcgis.7a64cf2b8e16.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'Oregon Wildfires'. Oregon Wildfires (from USA Wildfires Service)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a64cf2b8e164511bf3d2966feba7559
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
