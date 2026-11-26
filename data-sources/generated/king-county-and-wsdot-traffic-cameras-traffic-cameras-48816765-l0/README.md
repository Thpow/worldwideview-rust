# King County and WSDOT Traffic Cameras: Traffic Cameras

WorldWideView Rust data-source package for `arcgis.488167659ce5.l0`.

ArcGIS FeatureServer layer 'Traffic Cameras' from 'King County and WSDOT Traffic Cameras'. This data layer was originally developed to support the "My Commute" public website maintained by Road Services. Web-based cameras are a traffic management tool that provide real-time traffic information to traffic operators, the media, and the traveling public. Cameras are designed to increase the safety and efficiency of roadways and to inform dr

- ArcGIS item: https://www.arcgis.com/home/item.html?id=488167659ce544f3a525d0eb0bb9301c
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/TRAFFICCAMERA_POINT_2029/FeatureServer
- Layer: `Traffic Cameras` (`esriGeometryPoint`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
