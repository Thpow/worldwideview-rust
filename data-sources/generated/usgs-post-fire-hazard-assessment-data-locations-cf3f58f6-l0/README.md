# USGS Post Fire Hazard Assessment Data — locations

WorldWideView Rust data-source package for `arcgis.cf3f58f60f77.l0`.

ArcGIS FeatureServer layer 'locations' from 'USGS_Post_Fire_Hazard_Assessment_Data'. Point, Line, and Polygon data for supporting the USGS Landside Hazards Program's Postfire debris-flow hazards program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf3f58f60f774ad3b791ce5d90a0b92c
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/USGS_Post_Fire_Hazard_Assessment_Data/FeatureServer
- Layer: `locations` (`esriGeometryPoint`)
- Owner: `rschmitt@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
