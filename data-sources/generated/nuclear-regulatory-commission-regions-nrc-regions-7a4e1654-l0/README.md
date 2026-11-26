# Nuclear Regulatory Commission Regions — NRC Regions

WorldWideView Rust data-source package for `arcgis.7a4e1654e0c2.l0`.

ArcGIS FeatureServer layer 'NRC_Regions' from 'Nuclear Regulatory Commission Regions'. This feature layer, utilizing data from the Nuclear Regulatory Commission, displays its regions in the United States. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a4e1654e0c247c2b7683a59b47514d5
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NRC_Regions_1/FeatureServer
- Layer: `NRC_Regions` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
