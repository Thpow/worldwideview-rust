# USGS Streamflow Gauges 2023

WorldWideView Rust data-source package for `arcgis.21eb1251b204.l47`.

ArcGIS FeatureServer layer 'USGS Streamflow Gauges 2023' from 'USGS Streamflow Gauges 2023'. This dataset contains point features representing the location of real-time streamflow gauges maintained by the United States Geological Survey (USGS). Attributes for each gauge ID, station name, and a URL to a real-time streamflow conditions page are included in this dataset. This data was downloaded from the USGS on 5/1/2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21eb1251b20444d6b2e5a4b274cbdfdb
- Service: https://gisdata.in.gov/server/rest/services/Hosted/USGS_Streamflow_Gauges_2023/FeatureServer
- Layer: `USGS Streamflow Gauges 2023` (`esriGeometryPoint`)
- Owner: `IndianaMap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
