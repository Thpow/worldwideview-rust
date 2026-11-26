# PM2.5 Concentration

WorldWideView Rust data-source package for `arcgis.83ddc6d32c61.l0`.

ArcGIS FeatureServer layer 'PM25 Concentration' from 'PM2.5 Concentration '. This layer, also referred to as a measure on the Environmental Health Disparities (EHD) Map, estimates how particulate matter 2.5 pollution varies across Washington. Each census tract is assigned a rank from 1 to 10 that indicates how the tract compares with other tracts, where 1 is the least impacted and 10 is the most impacted. Long-term exposure

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83ddc6d32c61448f86ceadfd5fc4cebf
- Service: https://services8.arcgis.com/rGGrs6HCnw87OFOT/arcgis/rest/services/PM2_5_Concentration_Version_3/FeatureServer
- Layer: `PM25 Concentration` (`esriGeometryPolygon`)
- Owner: `Shelby.Bradford@doh.wa.gov_WADOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
