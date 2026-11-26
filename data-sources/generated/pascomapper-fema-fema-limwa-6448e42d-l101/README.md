# PascoMapper FEMA — FEMA Limwa

WorldWideView Rust data-source package for `arcgis.6448e42dc53b.l101`.

ArcGIS FeatureServer layer 'FEMA LiMWA' from 'PascoMapper_FEMA'. Storm_New (no FEMA flood zones) from the Original_ArcMapServices_Republished - MV_Storm_New

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6448e42dc53b45218ad5a24582819c03
- Service: https://services6.arcgis.com/Mo4MddfRHpFwT7UF/arcgis/rest/services/PascoMapper_FEMA/FeatureServer
- Layer: `FEMA LiMWA` (`esriGeometryPolyline`)
- Owner: `pascogisonline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
