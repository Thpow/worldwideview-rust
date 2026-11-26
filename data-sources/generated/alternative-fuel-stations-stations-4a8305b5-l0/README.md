# Alternative Fuel Stations: Stations

WorldWideView Rust data-source package for `arcgis.4a8305b53ed7.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Alternative Fuel Stations'. This layer displays the location of alternative fueling stations across the U.S. and Canada. Data is from the U.S. Department of Energy's National Laboratory of the Rockies (NLR) and is updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a8305b53ed7416795fc6a129ec989ee
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Alternate_Fuel/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
