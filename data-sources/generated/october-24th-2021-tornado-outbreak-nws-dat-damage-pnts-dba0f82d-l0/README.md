# October 24th 2021 Tornado Outbreak — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.dba0f82df0a1.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from 'October 24th 2021 Tornado Outbreak'. Web map of the tornado tracks for each of the five tornadoes that occurred on October 24, 2021. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dba0f82df0a14c49add17a1120e01b18
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/October_24th_2021_Tor_Outbreak/FeatureServer
- Layer: `nws_dat_damage_pnts` (`esriGeometryPoint`)
- Owner: `NWS.LSX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
