# Habitat Areas of Particular Concern — Nationwide HAPC B

WorldWideView Rust data-source package for `arcgis.fd0262cd0b68.l0`.

ArcGIS FeatureServer layer 'Nationwide_HAPC_B' from 'Habitat Areas of Particular Concern'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration (NOAA), displays habitat types and geographic areas as priorities for habitat conservation, management, and research in the United States. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fd0262cd0b684d51b9b55f515df1ee95
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Habitat_Areas_of_Particular_Concern_1/FeatureServer
- Layer: `Nationwide_HAPC_B` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
