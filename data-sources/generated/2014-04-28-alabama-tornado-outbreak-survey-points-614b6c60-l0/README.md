# Survey Points (4040b8)

WorldWideView Rust data-source package for `arcgis.614b6c602be6.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '2014/04/28 - Alabama Tornado Outbreak'. National Weather Service Storm Survey information regarding the tornado outbreak from April 28, 2014.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=614b6c602be64cab8333c094470899db
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/04282014_AlabamaTornadoes/FeatureServer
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
