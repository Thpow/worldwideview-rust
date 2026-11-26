# Storm Intel

WorldWideView Rust data-source package for `arcgis.b0621e3416af.l1`.

ArcGIS FeatureServer layer 'Storm_Polygons_20250711_2141z' from 'Storm Intel'. The Baron Storm Intel service identifies the likely threats from a thunderstorm, its direction, and the likely arrival time of impacts up to 60 minutes in advance.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b0621e3416af41cc9e20575ae1d9a978
- Service: https://services6.arcgis.com/LT1iWT50Endhh6TU/arcgis/rest/services/StormIntel/FeatureServer
- Layer: `Storm_Polygons_20250711_2141z` (`esriGeometryPolygon`)
- Owner: `jeffhuffman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
