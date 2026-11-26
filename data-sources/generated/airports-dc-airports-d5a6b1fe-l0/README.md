# DC Airports

WorldWideView Rust data-source package for `arcgis.d5a6b1fe15f1.l0`.

ArcGIS FeatureServer layer 'DC_Airports' from 'Airports'. The purpose of this layer is to display public and private airplane runways within Douglas County, WA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5a6b1fe15f1494599167cd7b8972aad
- Service: https://services2.arcgis.com/fjst9C4kBtvXuiLQ/arcgis/rest/services/Airports/FeatureServer
- Layer: `DC_Airports` (`esriGeometryPolygon`)
- Owner: `tlarsen_DouglasWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
