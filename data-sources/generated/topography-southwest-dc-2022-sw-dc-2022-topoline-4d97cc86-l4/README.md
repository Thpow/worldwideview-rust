# Topography Southwest DC - 2022 — SW DC 2022 TopoLine

WorldWideView Rust data-source package for `arcgis.4d97cc86b607.l4`.

ArcGIS FeatureServer layer 'SW_DC_2022_TopoLine' from 'Topography Southwest DC - 2022'. 0.6 meter contours from lidar flown in a single lift on January 24, 2022, and a short re-flight on January 26, 2022. This data is used for the planning and management of Washington, D.C. by local government agencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d97cc86b6074c6a8e3ce2e5468eebc4
- Service: https://services.arcgis.com/neT9SoYxizqTHZPH/arcgis/rest/services/Topography_Southwest_DC/FeatureServer
- Layer: `SW_DC_2022_TopoLine` (`esriGeometryPolyline`)
- Owner: `DCGISopendata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
