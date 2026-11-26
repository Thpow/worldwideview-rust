# Dublink

WorldWideView Rust data-source package for `arcgis.e67672b03160.l0`.

ArcGIS FeatureServer layer 'Dublink' from 'Dublink'. Communications fiber and conduit around Dublin OH, USA. Contact GIS@dublin.oh.us for details.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e67672b0316041148a488b9e4d214dbd
- Service: https://services1.arcgis.com/NqY8dnPSEdMJhuRw/arcgis/rest/services/Dublink/FeatureServer
- Layer: `Dublink` (`esriGeometryPolyline`)
- Owner: `DublinOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
