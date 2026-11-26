# AHPS River Gauge Locations — national shapefile obs

WorldWideView Rust data-source package for `arcgis.49f1d462106c.l0`.

ArcGIS FeatureServer layer 'national_shapefile_obs' from 'AHPS River Gauge Locations'. This layer is a subset of the shapefile containing all gauges in the United States. This layer is cut to the LSX CWA and reflects the maximum river stage during late June 2021, when river flooding occurred in several tributaries and mainstems. THIS IS NOT LIVE DATA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49f1d462106c47239a6c10241c97af34
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/national_shapefile_obs/FeatureServer
- Layer: `national_shapefile_obs` (`esriGeometryPoint`)
- Owner: `NWS.LSX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
