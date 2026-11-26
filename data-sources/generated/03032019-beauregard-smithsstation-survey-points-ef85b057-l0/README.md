# Survey Points (f29536)

WorldWideView Rust data-source package for `arcgis.ef85b057bb3b.l0`.

ArcGIS FeatureServer layer 'Survey Points' from '03032019_Beauregard_SmithsStation'. National Weather Service Birmingham, AL PRELIMINARY Storm Survey information regarding the devastating Beauregard-Smiths Station EF-4 Tornado from March 3, 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef85b057bb3b4c249a6dd0af2b99f743
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/03032019_Beauregard_SmithsStation/FeatureServer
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
