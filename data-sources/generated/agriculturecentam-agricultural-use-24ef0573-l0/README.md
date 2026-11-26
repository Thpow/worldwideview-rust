# Agriculture Cent Am — Agricultural Use

WorldWideView Rust data-source package for `arcgis.24ef05738c03.l0`.

ArcGIS FeatureServer layer 'Agricultural Use' from 'AgricultureCentAm'. Agr_use represents areas of agricultural land use in Central America. The types of land use include crop land, forest, irrigated land, non-irrigated land, grazing land, sand, wetlands, and forested wetlands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24ef05738c034402b3f98268f68af79e
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/AgricultureCentAm/FeatureServer
- Layer: `Agricultural Use` (`esriGeometryPolygon`)
- Owner: `MappingOurWorld`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
