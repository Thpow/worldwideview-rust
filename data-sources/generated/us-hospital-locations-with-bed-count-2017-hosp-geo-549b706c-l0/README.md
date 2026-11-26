# US Hospital Locations with Bed Count, 2017 — hosp geo

WorldWideView Rust data-source package for `arcgis.549b706c1c23.l0`.

ArcGIS FeatureServer layer 'hosp_geo' from 'US Hospital Locations with Bed Count, 2017'. NOTE: Layer is depreciated because an updated layer is available, please use this instead; it can be found here: https://nmcdc.maps.arcgis.com/home/item.html?id=56213bc129004746a0cf7323c65243f5 . Hospital-level bed data - This file has basic hospital information and bed counts with CMS for 4,766 US Hospitals. Data come from the most recently filed 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=549b706c1c2349d4a0276cf0936e64c6
- Service: https://services.arcgis.com/LGtNQDlIZBdntoA9/arcgis/rest/services/hosp_geo/FeatureServer
- Layer: `hosp_geo` (`esriGeometryPoint`)
- Owner: `EMcRae_NMCDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
