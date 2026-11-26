# Aviation Runway Outline

WorldWideView Rust data-source package for `arcgis.32f759a0633e.l0`.

ArcGIS FeatureServer layer 'AviationRunwayOutline' from 'Aviation Runway Outline'. A polygon feature class that represents Runway outline for Miami International Airport.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=32f759a0633e4399a45fcb849fcb6387
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/AviationRunwayOutline_gdb/FeatureServer
- Layer: `AviationRunwayOutline` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
