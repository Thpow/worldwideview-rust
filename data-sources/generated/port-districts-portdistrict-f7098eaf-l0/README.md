# Port Districts — Port District (BC 014)

WorldWideView Rust data-source package for `arcgis.f7098eaf9e35.l0`.

ArcGIS FeatureServer layer 'PortDistrict' from 'Port_Districts'. Polygon geometry dataset showing the boundaries of port districts in Benton County, WA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f7098eaf9e354c23987f4858c6d37588
- Service: https://services7.arcgis.com/NURlY7V8UHl6XumF/arcgis/rest/services/Port_Districts/FeatureServer
- Layer: `PortDistrict` (`esriGeometryPolygon`)
- Owner: `BC_014`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
