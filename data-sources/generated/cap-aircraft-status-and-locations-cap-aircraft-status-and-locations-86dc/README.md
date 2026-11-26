# CAP Aircraft Status and Locations

WorldWideView Rust data-source package for `arcgis.86dcbe04ae93.l0`.

ArcGIS FeatureServer layer 'CAP_Aircraft_Status_and_Locations' from 'CAP Aircraft Status and Locations'. This is an Authoritative hosted feature layer of Civil Air Patrol aircraft locations and their current status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=86dcbe04ae934c9c84cc01d76e540f42
- Service: https://services9.arcgis.com/U0vgiXgwLpyQDfbW/arcgis/rest/services/CAP_Aircraft_Status_and_Locations/FeatureServer
- Layer: `CAP_Aircraft_Status_and_Locations` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
