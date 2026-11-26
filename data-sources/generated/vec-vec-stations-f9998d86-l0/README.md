# VEC — VEC Stations

WorldWideView Rust data-source package for `arcgis.f9998d86314f.l0`.

ArcGIS FeatureServer layer 'VEC Stations' from 'VEC'. Show the locations of active vehicle emissions inspection stations statewide in Arizona. The intention with which the data set was developed is for general reference only. It is representative only presenting a single point in time for Vehicle Emissions Control (VEC) locations. It is not the final or authoritative legal documentation for these loca

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9998d86314f49df9f985d24c40668b9
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/VEC/FeatureServer
- Layer: `VEC Stations` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
