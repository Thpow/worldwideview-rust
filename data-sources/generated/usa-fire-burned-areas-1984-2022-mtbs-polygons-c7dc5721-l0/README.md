# USA Fire Burned Areas 1984 - 2022: MTBS_Polygons

WorldWideView Rust data-source package for `arcgis.c7dc5721f6ab.l0`.

ArcGIS FeatureServer layer 'MTBS_Polygons' from 'USA Fire Burned Areas 1984 - 2022'. Archive of fire polygons in the USA from 1984 - 2022 from the USGS and US Forest Service's Monitoring Trends in Burn Severity program. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7dc5721f6ab42f5a515ae7f832115a9
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/MTBS_Polygons_v1/FeatureServer
- Layer: `MTBS_Polygons` (`esriGeometryPolygon`)
- Owner: `esri_landscape2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
