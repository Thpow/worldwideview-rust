# Survey Points (9781ed)

WorldWideView Rust data-source package for `arcgis.85be60bf4271.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '12162019_Tornadoes'. National Weather Service Storm Survey information regarding tornadoes from December 16, 2019 within the NWS Birmingham County Warning Area (CWA). Included are storm survey damage points with pictures where available, tornado damage paths, and estimated damage swath information where applicable.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85be60bf42714dc98a99971ebec4d015
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/12162019_Tornadoes/FeatureServer
- Layer: `Survey Points` (`esriGeometryPoint`)
- Owner: `NWS.BMX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
