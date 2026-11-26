# Public Emergency Map Local Hazard Area View — Local Hazard Area

WorldWideView Rust data-source package for `arcgis.b543d4ae27fe.l0`.

ArcGIS FeatureServer layer 'Local Hazard Area' from 'Public Emergency Map Local Hazard Area View'. The hazard impact areas for an emergency incident.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b543d4ae27fe49ee99be80fc7141fb09
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Public_Emergency_Map_Local_Hazard_Area_View/FeatureServer
- Layer: `Local Hazard Area` (`esriGeometryPolygon`)
- Owner: `laco_eoc_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
