# Historical Hurricanes — Hurricane Points A

WorldWideView Rust data-source package for `arcgis.0cc8050831a1.l0`.

ArcGIS FeatureServer layer 'Hurricane_Points_A' from 'Historical Hurricanes'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays global hurricanes from 1842-2025. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0cc8050831a145289408f6dac8d4ad7b
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/IBTrACS_ALL_list_v04r00_points_1/FeatureServer
- Layer: `Hurricane_Points_A` (`esriGeometryPoint`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
