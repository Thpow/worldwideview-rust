# Flood of 1993 River Gauges — national shapefile obs

WorldWideView Rust data-source package for `arcgis.b518947bfe90.l0`.

ArcGIS FeatureServer layer 'national_shapefile_obs' from 'Flood of 1993 River Gauges'. Location of river gauges with available hydrographs from the Flood of 1993.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b518947bfe90462ab6321fcf1c1147d9
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Flood_of_1993_River_Gauges_WFL1/FeatureServer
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
