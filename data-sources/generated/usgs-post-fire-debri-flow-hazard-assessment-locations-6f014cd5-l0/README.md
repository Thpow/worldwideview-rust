# USGS Post-Fire Debri Flow Hazard Assessment — locations

WorldWideView Rust data-source package for `arcgis.6f014cd5f08a.l0`.

ArcGIS FeatureServer layer 'locations' from 'USGS Post-Fire Debri Flow Hazard Assessment'. Saved copy of live point data that supports the USGS Landside Hazards Program. For the full dataset and more information, refer to: https://landslides.usgs.gov/hazards/postfire_debrisflow/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f014cd5f08a4a47aea70d29011635fc
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/USGS_Post_Fire_Hazard_Assessment_Data/FeatureServer
- Layer: `locations` (`esriGeometryPoint`)
- Owner: `RMA_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
