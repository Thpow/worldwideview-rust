# Topography Northwest DC - 2022 — NW DC 2022 TopoLine

WorldWideView Rust data-source package for `arcgis.b28ebf22ee1b.l2`.

ArcGIS FeatureServer layer 'NW_DC_2022_TopoLine' from 'Topography Northwest DC - 2022'. 0.6 meter contours from lidar flown in a single lift on January 24, 2022, and a short re-flight on January 26, 2022. This data is used for the planning and management of Washington, D.C. by local government agencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b28ebf22ee1b4664aacdb63432708ab3
- Service: https://services.arcgis.com/neT9SoYxizqTHZPH/arcgis/rest/services/Topography_Northwest_DC/FeatureServer
- Layer: `NW_DC_2022_TopoLine` (`esriGeometryPolyline`)
- Owner: `DCGISopendata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
