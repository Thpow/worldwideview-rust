# Railroads (JoeMerritt)

WorldWideView Rust data-source package for `arcgis.dae11ae73683.l0`.

ArcGIS FeatureServer layer 'Railroads' from 'Railroads'. Railroad centerlines digitized from Aerial Photography of active railroads within Clinton County. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dae11ae7368343838c696969b5c3da65
- Service: https://services1.arcgis.com/tAhcHWpOD9ygNPbJ/arcgis/rest/services/Railroads/FeatureServer
- Layer: `Railroads` (`esriGeometryPolyline`)
- Owner: `JoeMerritt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
