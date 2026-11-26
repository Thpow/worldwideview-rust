# Evo Charging Stations

WorldWideView Rust data-source package for `arcgis.afd7ad5b6764.l0`.

ArcGIS FeatureServer layer 'EvoChargingStations' from 'Evo Charging Stations'. Locations of Evo charging stations found around the City of Maple Ridge.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afd7ad5b67644cadb72d566d35533a8c
- Service: https://services8.arcgis.com/5BI85L7dtV6PVZGB/arcgis/rest/services/Evo_Charging_Stations/FeatureServer
- Layer: `EvoChargingStations` (`esriGeometryPoint`)
- Owner: `Maple_Ridge_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
