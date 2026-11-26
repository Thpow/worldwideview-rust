# Snow Clearing Lines

WorldWideView Rust data-source package for `arcgis.2d750b008492.l0`.

ArcGIS FeatureServer layer 'Snow Clearing Lines' from 'Snow Clearing Lines'. This dataset was created for visually locating road maintenance snow and ice lines.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d750b0084924b9d87889469af0a5fff
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Snow_Clearing_Line/FeatureServer
- Layer: `Snow Clearing Lines` (`esriGeometryPolyline`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
