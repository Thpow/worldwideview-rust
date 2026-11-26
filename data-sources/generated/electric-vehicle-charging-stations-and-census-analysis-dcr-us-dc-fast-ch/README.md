# Electric Vehicle Charging Stations and Census Analysis DCR — US DC Fast Charging Lessthan8ports

WorldWideView Rust data-source package for `arcgis.fc7010409fc1.l49`.

ArcGIS FeatureServer layer 'US DC Fast Charging Lessthan8ports 24hr Tesla' from 'Electric Vehicle Charging Stations and Census Analysis_DCR'. This Web map contains location information from the National Renewable Energy Laboratory showing details of where Level 1, Level 2, and DC Fast Stations are located as of December 2023. Additional buffer layers are included to show the differences in the Tesla versus non-Tesla network as well as comparing the number of station that have 8 or less v

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc7010409fc14f38b67c4e9d5eaf1ea1
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/Electric_Vehicle_Charging_Stations_and_Census_Analysis_WFL1/FeatureServer
- Layer: `US DC Fast Charging Lessthan8ports 24hr Tesla` (`esriGeometryPoint`)
- Owner: `dreyno40_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
