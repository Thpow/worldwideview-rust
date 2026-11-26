# December 10th, 2021 Tornado Tracks - St. Louis CWA — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.32cd6111aab6.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from 'December 10th, 2021 Tornado Tracks - St. Louis CWA'. Updated tracks from the Damage Assessment Tool of all 12/10/2021 tornadoes in the LSX CWA. This layer is used in the 12/10 Tornado Outbreak StoryMap.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=32cd6111aab64f49bc89a00a663061e2
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Mar2022_Dec10TornadoesLSX/FeatureServer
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
