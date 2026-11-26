# Precipitation Stations 2018

WorldWideView Rust data-source package for `arcgis.3e1f5ab47718.l0`.

ArcGIS FeatureServer layer 'Precipitation Stations 2018' from 'Precipitation Stations 2018'. PRECIPITATION_NETWORK_TOTALS_2010-2018WYS_COCORAHS_IN.GDB was produced to provide access to the locations of precipitation monitoring stations of the CoCoRaHS Network and estimated total annual precipitation data arranged by water-year (October 1st through September 30st) for years 2010 through 2018, in a GIS environment.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e1f5ab47718454fbc3746071d3fb840
- Service: https://gisdata.in.gov/server/rest/services/Hosted/Precipitation_Stations_2018/FeatureServer
- Layer: `Precipitation Stations 2018` (`esriGeometryPoint`)
- Owner: `IndianaMap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
