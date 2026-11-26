# Electric Vehicle Charging Stations (esri livefeeds2)

WorldWideView Rust data-source package for `arcgis.2ab0ad7a13ce.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Electric Vehicle Charging Stations'. This layer displays electric vehicle charging stations across the U.S. and Canada. Data is sourced from the U.S. Department of Energy's National Laboratory of the Rockies (NLR) and is updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ab0ad7a13ce4148b567a5ba039ff46e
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
