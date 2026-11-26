# October 24th, 2021 Tornado Outbreak Updated Tracks — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.8ddcb452172f.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from 'October 24th, 2021 Tornado Outbreak Updated Tracks'. Updated DAT shapefiles for 10/24/21 tornadoes. This layer supplements the October 24th, 2021 Event Summary for NWS St. Louis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ddcb452172f4bfc803fe9ce7c0aca2b
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/102421_Updated_Tracks/FeatureServer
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
