# GlassFirePerimeter: GlassFirePerimeter

WorldWideView Rust data-source package for `arcgis.eee557d908a3.l0`.

ArcGIS FeatureServer layer 'GlassFirePerimeter' from 'GlassFirePerimeter'. Cal Fire Perimeter of 2020 Glass Fire within Sonoma County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eee557d908a34f9ea65bdca04ae684f2
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/GlassFirePerimeter/FeatureServer
- Layer: `GlassFirePerimeter` (`esriGeometryPolygon`)
- Owner: `sc_prmdgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
