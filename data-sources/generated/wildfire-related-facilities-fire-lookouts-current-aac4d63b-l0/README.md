# Wildfire Related Facilities — Fire Lookouts Current

WorldWideView Rust data-source package for `arcgis.aac4d63bfa72.l0`.

ArcGIS FeatureServer layer 'Fire_Lookouts_Current' from 'Wildfire Related Facilities'. The lookouts layer may be used to display lookout locations, perform visibility analysis on a Digital Elevation Model (DEM), and measure observed smoke distance. https://ftp.gis.oregon.gov/framework/Preparedness/Wildfire__Related_Facilities.Zip

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aac4d63bfa72440eb098563be1648512
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/Wildfire_Related_Facilities/FeatureServer
- Layer: `Fire_Lookouts_Current` (`esriGeometryPoint`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
