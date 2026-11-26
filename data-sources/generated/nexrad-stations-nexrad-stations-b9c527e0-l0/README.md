# Nexrad Stations

WorldWideView Rust data-source package for `arcgis.b9c527e0cb6d.l0`.

ArcGIS FeatureServer layer 'NEXRAD Stations' from 'NEXRAD Stations'. This dataset consists of Level II and Level III weather radar data collected from Next-Generation Radar (NEXRAD) stations located in the contiguous United States, Alaska, Hawaii, U.S. territories and at military base sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b9c527e0cb6d4c7fac39981f966fdd65
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NEXRAD_Stations/FeatureServer
- Layer: `NEXRAD Stations` (`esriGeometryPoint`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
