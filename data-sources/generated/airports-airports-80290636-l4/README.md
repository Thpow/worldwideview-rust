# Airports (niagararegion)

WorldWideView Rust data-source package for `arcgis.8029063694a5.l4`.

ArcGIS FeatureServer layer 'Airports' from 'Airports'. An Airport is a point feature that identifies a tract of land maintained for the landing and takeoff of aircrafts as well as for discharging passengers and cargo.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8029063694a541f9a876d069ebe8d418
- Service: https://services1.arcgis.com/WxiLK82TWf8W3O3f/arcgis/rest/services/OpenData_Airports/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `niagararegion`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
