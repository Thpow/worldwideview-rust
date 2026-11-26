# Survey Points (NWS.GIS Mutual Aid noaa)

WorldWideView Rust data-source package for `arcgis.646ebb13fd49.l0`.

ArcGIS FeatureServer layer 'Survey Points' from 'December 10th-11th, 2021 Tornado Outbreak Damage Survey Data'. National Weather Service Storm Survey GIS Data following the December 10th-11th, 2021 Tornado Outbreak.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=646ebb13fd4946769ec841f4574f33ec
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/12102021_Outbreak/FeatureServer
- Layer: `Survey Points` (`esriGeometryPoint`)
- Owner: `NWS.GISMutualAid_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
