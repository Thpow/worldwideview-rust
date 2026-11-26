# City Limit Boundary for Redding — City Limit

WorldWideView Rust data-source package for `arcgis.8544be13e962.l0`.

ArcGIS FeatureServer layer 'City Limit' from 'City Limit Boundary for Redding'. This service depicts the official corporate limits of the City of Redding, providing critical boundary data for municipal governance and planning. Layer last updated 6/16/21 to include newly annexed area in the City (Annextion No. AN-1-04 and Campo Called Area)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8544be13e9624f3894631c08d4448beb
- Service: https://services2.arcgis.com/3cLBYFivUvlzVu0H/arcgis/rest/services/CityLimits/FeatureServer
- Layer: `City Limit` (`esriGeometryPolygon`)
- Owner: `gisdivision_redding`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
