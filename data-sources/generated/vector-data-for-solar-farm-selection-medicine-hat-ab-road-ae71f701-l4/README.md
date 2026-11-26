# Vector data for solar farm selection - Medicine Hat, AB — Road

WorldWideView Rust data-source package for `arcgis.ae71f70186ad.l4`.

ArcGIS FeatureServer layer 'Road' from 'Vector data for solar farm selection - Medicine Hat, AB'. This Web Map displays the base features used for mapping constraint areas in which solar farms cannot be located in Medicine Hat, AB.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae71f70186ad4a37849ef26f50a2a3e8
- Service: https://services.arcgis.com/xYjDUN35YwdCEcMm/arcgis/rest/services/Restricted_Areas_for_Solar_Farm_Locations_in_Medicine_Hat__AB_WFL1/FeatureServer
- Layer: `Road` (`esriGeometryPolyline`)
- Owner: `BGIS_DT_W23_OscarAndrade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
