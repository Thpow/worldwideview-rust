# Roads (GISAdmin MontereyCo)

WorldWideView Rust data-source package for `arcgis.dbc65a8f741a.l0`.

ArcGIS FeatureServer layer 'Roads' from 'Roads'. Originally created to support address location and route planning. Route planning is now its primary function. Since address location is now supported by other data, this dataset may instead be developed to support road maintenance applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbc65a8f741a42c79da23e5ddfbf56b3
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/Roads/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `GISAdmin_MontereyCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
