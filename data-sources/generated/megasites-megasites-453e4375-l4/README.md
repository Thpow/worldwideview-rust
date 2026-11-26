# Megasites: Megasites

WorldWideView Rust data-source package for `arcgis.453e4375a174.l4`.

ArcGIS FeatureServer layer 'Megasites' from 'Megasites'. To display the Megasite Areas in Pittsylvania County to Pittsylvania County E-911, Pittsylvania County Departments and the Pittsylvania County GIS Website for Public Use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=453e4375a17441b085c20c4459939121
- Service: https://services2.arcgis.com/mTpBDvIjv8OhMDVd/arcgis/rest/services/Megasites/FeatureServer
- Layer: `Megasites` (`esriGeometryPolygon`)
- Owner: `barryguidry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
