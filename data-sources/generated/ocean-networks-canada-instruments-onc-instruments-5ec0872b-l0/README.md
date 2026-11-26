# Ocean Networks Canada Instruments — ONC Instruments

WorldWideView Rust data-source package for `arcgis.5ec0872b18c3.l0`.

ArcGIS FeatureServer layer 'ONC_Instruments' from 'Ocean Networks Canada Instruments'. Point feature layer representing the locations of currently deployed instruments within Ocean Networks Canada’s observatory infrastructure. Features correspond to individual scientific devices across subsea, coastal, and terrestrial networks supporting continuous and near real-time environmental monitoring and research.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ec0872b18c3419bb40a0ed2353af225
- Service: https://services2.arcgis.com/qRqOFxxnwUHOSocZ/arcgis/rest/services/ONC_Instruments/FeatureServer
- Layer: `ONC_Instruments` (`esriGeometryPoint`)
- Owner: `OceanNetworksCanada`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
