# Data Center Project — DEQ Air Monitoring Site

WorldWideView Rust data-source package for `arcgis.a6f6b2b3b627.l0`.

ArcGIS FeatureServer layer 'DEQ Air Monitoring Site' from 'Data Center Project'. Web layer containing data center locations for Loudoun Co and Prince William Co, APEX sensor locations, DEQ Air monitoring site in Ashburn and Long Park, and potential sensor locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a6f6b2b3b6274897995fab61c983e9f4
- Service: https://services2.arcgis.com/SbxFMy5nFd6wmwCw/arcgis/rest/services/Data_Center_Project/FeatureServer
- Layer: `DEQ Air Monitoring Site` (`esriGeometryPoint`)
- Owner: `giancarlo.racanelli_VADEQ`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
