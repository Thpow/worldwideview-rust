# Fault Traces

WorldWideView Rust data-source package for `arcgis.71991d2b3ff5.l0`.

ArcGIS FeatureServer layer 'Fault Traces' from 'Fault Traces'. This map will assist cities and counties in fulfilling their responsibility to prohibit the location of developments and structures for human occupancy.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71991d2b3ff54cba9d84f1ba4c65e242
- Service: https://gis.santamonica.gov/server/rest/services/Fault_Traces/FeatureServer
- Layer: `Fault Traces` (`esriGeometryPolyline`)
- Owner: `smgov_agoladmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
