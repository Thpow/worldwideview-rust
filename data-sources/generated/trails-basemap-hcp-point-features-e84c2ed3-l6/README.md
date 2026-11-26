# Trails Basemap — HCP POINT Features

WorldWideView Rust data-source package for `arcgis.e84c2ed3266a.l6`.

ArcGIS FeatureServer layer 'HCP_POINT_FEATURES' from 'Trails Basemap'. This layer shows the types of land cover, trails, and point features of Hibernia Park.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e84c2ed3266a49b181bb2d5094aa504d
- Service: https://services.arcgis.com/8MqUfIH3ilrffIf0/arcgis/rest/services/Trails_Basemap/FeatureServer
- Layer: `HCP_POINT_FEATURES` (`esriGeometryPoint`)
- Owner: `sreyes1@swarthmore.edu_Swarthmore`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
