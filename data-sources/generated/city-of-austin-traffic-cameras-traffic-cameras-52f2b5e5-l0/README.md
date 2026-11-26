# City of Austin Traffic Cameras: traffic_cameras

WorldWideView Rust data-source package for `arcgis.52f2b5e51b9a.l0`.

ArcGIS FeatureServer layer 'traffic_cameras' from 'City of Austin Traffic Cameras'. This dataset contains information about traffic cameras in Austin, TX. Traffic cameras are owned and operated by the City of Austin Transportation Department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52f2b5e51b9a4b5e918b0be5646f27b2
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/TRANSPORTATION_traffic_cameras/FeatureServer
- Layer: `traffic_cameras` (`esriGeometryPoint`)
- Owner: `ATD_Publisher_Scripts`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
