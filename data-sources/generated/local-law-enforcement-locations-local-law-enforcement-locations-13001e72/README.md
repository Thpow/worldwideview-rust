# Local_Law_Enforcement_Locations: Local_Law_Enforcement_Locations

WorldWideView Rust data-source package for `arcgis.13001e722584.l0`.

ArcGIS FeatureServer layer 'Local_Law_Enforcement_Locations' from 'Local_Law_Enforcement_Locations'. Locations of Law Enforcement Stations across the United States per HIFLD sources. Data downloaded at: https://hifld-geoplatform.opendata.arcgis.com/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13001e7225844e56a2bbe3263bd64619
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Local_Law_Enforcement_Locations/FeatureServer
- Layer: `Local_Law_Enforcement_Locations` (`esriGeometryPoint`)
- Owner: `NWS.CYS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
