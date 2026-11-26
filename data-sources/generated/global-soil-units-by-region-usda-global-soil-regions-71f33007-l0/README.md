# Global soil units by region — USDA Global Soil Regions

WorldWideView Rust data-source package for `arcgis.71f330072c1c.l0`.

ArcGIS FeatureServer layer 'USDA Global Soil Regions' from 'Global soil units by region'. Derived from UNESCO FAO Global Soil Map of the World. Suitable for classroom instruction only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71f330072c1c4454800915fe93b7962f
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/USDA_Global_Soil_Regions/FeatureServer
- Layer: `USDA Global Soil Regions` (`esriGeometryPolygon`)
- Owner: `Esri_GeoInquiry_APHG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
