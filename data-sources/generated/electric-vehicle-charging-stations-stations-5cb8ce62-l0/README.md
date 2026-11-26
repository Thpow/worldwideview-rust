# Electric Vehicle Charging Stations (stevenaviles UO)

WorldWideView Rust data-source package for `arcgis.5cb8ce62c24f.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Electric Vehicle Charging Stations'. This layer displays electric vehicle charging stations across the U.S. and Canada. Data is sourced from the U.S. Department of Energy's National Renewable Energy Lab (NREL) and is updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cb8ce62c24f4a28ae49a13ab7174c7e
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Alternate_Fuel/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `stevenaviles_UO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
