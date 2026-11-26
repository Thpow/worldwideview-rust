# Florida State Waters

WorldWideView Rust data-source package for `arcgis.8429572add8a.l0`.

ArcGIS FeatureServer layer 'Florida_State_Waters' from 'Florida State Waters'. The Marine Jurisdiction data set is a standardized compilation of published marine boundaries from the NOAA Office of Coast Survey and the Minerals Management Service. Authoritative marine boundary data and information is available from the Agency of Responsibility, although often only at a regional-scale and in a number of differing and disparate 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8429572add8a43ccbadf0133fc4c1c1f
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Florida_State_Waters/FeatureServer
- Layer: `Florida_State_Waters` (`esriGeometryPolyline`)
- Owner: `Mimi.Diorio_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
