# Dec102021 Tornadoes LSX — nws dat damage pnts

WorldWideView Rust data-source package for `arcgis.e9bc8e95d357.l0`.

ArcGIS FeatureServer layer 'nws_dat_damage_pnts' from 'Dec102021TornadoesLSX'. Updated tracks from the Damage Assessment Tool of all 12/10/2021 tornadoes in the LSX CWA. This layer is used in the 12/10 Tornado Outbreak StoryMap.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9bc8e95d35745afbe2cb9a70f38c8fd
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Dec102021TornadoesLSX/FeatureServer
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
