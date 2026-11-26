# Monroe County Survey Utility — PLSS Monument Records

WorldWideView Rust data-source package for `arcgis.c80c13c7d588.l0`.

ArcGIS FeatureServer layer 'PLSS Monument Records' from 'Monroe_County_Survey_Utility'. PLSS Monument Records, PLSS Section Lines, Monroe County Line, Civil Divisions (aka Political Townships), Parcels, and other selected layers from the Monroe County GIS that may be helpful to land surveyors. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c80c13c7d58846f0bbd73d5faa01806f
- Service: https://services1.arcgis.com/nYfGJ9xFTKW6VPqW/arcgis/rest/services/Monroe_County_Survey_Utility/FeatureServer
- Layer: `PLSS Monument Records` (`esriGeometryPoint`)
- Owner: `MoCo_Surveyor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
