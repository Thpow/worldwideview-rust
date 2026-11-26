# Augustana College Thermographic Imaging — SG North GeoTag

WorldWideView Rust data-source package for `arcgis.6cb2cb2ea9ff.l1`.

ArcGIS FeatureServer layer 'SG_North_GeoTag' from 'Augustana College Thermographic Imaging: Seminary Quadrant'. This Feature Layer contains thermal images of buildings located in the Seminary Quadrant of Augustana College. The images have been Geo-Refrenced to the points where the original photo was taken.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6cb2cb2ea9ff4ad58ec9ca40bb7a2526
- Service: https://services3.arcgis.com/b2QfyupaTyXpQw25/arcgis/rest/services/Seminary_Quadrant_WFL1/FeatureServer
- Layer: `SG_North_GeoTag` (`esriGeometryPoint`)
- Owner: `loganpierard18`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
