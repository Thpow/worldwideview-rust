# Electric Vehicle Charging Stations (dasbury storymaps)

WorldWideView Rust data-source package for `arcgis.b570b1acc6ff.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Electric Vehicle Charging Stations'. This layer displays the location of alternative fueling stations across the U.S. and Canada. Data is from the US Department of Energy's National Renewable Energy Laboratory (NREL) and is updated daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b570b1acc6ff4418ad77bbdaec6db994
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Alternate_Fuel/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `dasbury_storymaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
