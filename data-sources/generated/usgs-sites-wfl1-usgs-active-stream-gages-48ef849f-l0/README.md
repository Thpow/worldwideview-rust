# USGS Sites — USGS Active Stream Gages

WorldWideView Rust data-source package for `arcgis.48ef849fc7f8.l0`.

ArcGIS FeatureServer layer 'USGS Active Stream Gages' from 'USGS Sites_WFL1'. stream gage sites, snow survey sites, groundwater wells, weather stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48ef849fc7f845dfa8feaf05856e04b9
- Service: https://services1.arcgis.com/0EOqWPtpCmgQr2ay/arcgis/rest/services/USGS_Sites_WFL1/FeatureServer
- Layer: `USGS Active Stream Gages` (`esriGeometryPoint`)
- Owner: `coagis_org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
