# USA_Wildfires_v1: Current_Incidents

WorldWideView Rust data-source package for `arcgis.be956e58e9dc.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'USA_Wildfires_v1'. This layer was setup up by GIS Inc to be used by ArcEnterprise's GeoEvent Server. The process that uses this layer compares fires from this layer against the polygon feature service NPSGFire7DayForecast.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be956e58e9dc4cfaa880c3651ccbd53c
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `SitUnit_AZDEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
