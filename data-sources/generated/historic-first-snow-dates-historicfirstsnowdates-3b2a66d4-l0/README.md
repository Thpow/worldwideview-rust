# Historic First Snow Dates: HistoricFirstSnowDates

WorldWideView Rust data-source package for `arcgis.3b2a66d4433f.l0`.

ArcGIS FeatureServer layer 'HistoricFirstSnowDates' from 'Historic First Snow Dates'. This data show the historic date by which there’s a 50% chance of at least 0.1” of snow on the ground, based on each location’s snowfall history from 1981-2010, calculated from the latest U.S. Climate Normals from NOAA NCEI

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b2a66d4433f4e91bbea64b965ab6d55
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/HistoricFirstSnowDates/FeatureServer
- Layer: `HistoricFirstSnowDates` (`esriGeometryPoint`)
- Owner: `oar.cee_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
