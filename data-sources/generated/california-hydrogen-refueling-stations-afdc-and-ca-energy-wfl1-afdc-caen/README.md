# California Hydrogen Refueling Stations AFDC and CA Energy — AFDC CAEnergy Fuel Stations Final

WorldWideView Rust data-source package for `arcgis.1bb55dd5ada0.l1`.

ArcGIS FeatureServer layer 'AFDC_CAEnergy_FuelStations_Final' from 'California Hydrogen Refueling Stations_ AFDC and CA Energy_WFL1'. Consolidation of Alternative Fuels Data Center (accessed: 10/28/2022) and California Energy Commission (accessed 11/07/2022) Data of Hydrogen Refueling stations in California on one map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1bb55dd5ada040b998a58aab7b2298f4
- Service: https://services5.arcgis.com/DUEds7wHxhV5Wos2/arcgis/rest/services/California_Hydrogen_Refueling_Stations__AFDC_and_CA_Energy_WFL1/FeatureServer
- Layer: `AFDC_CAEnergy_FuelStations_Final` (`esriGeometryPoint`)
- Owner: `rogerly`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
