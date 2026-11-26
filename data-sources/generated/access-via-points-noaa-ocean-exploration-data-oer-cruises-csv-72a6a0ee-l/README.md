# Access via Points - NOAA Ocean Exploration Data — OER Cruises CSV

WorldWideView Rust data-source package for `arcgis.72a6a0eef575.l0`.

ArcGIS FeatureServer layer 'OER_Cruises_CSV' from 'Access via Points - NOAA Ocean Exploration Data'. This feature layer provides access to NOAA Ocean Exploration data (collected from 1999-present), including NOAA Ship Okeanos Explorer expeditions. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72a6a0eef575419a94cce80856e3ded9
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/OER_Cruises_CSV/FeatureServer
- Layer: `OER_Cruises_CSV` (`esriGeometryPoint`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
