# Cmluca — Military Air Space

WorldWideView Rust data-source package for `arcgis.e96517620030.l0`.

ArcGIS FeatureServer layer 'Military Air Space' from 'CMLUCA'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9651762003047acaa8a3241dafe297f
- Service: https://services3.arcgis.com/uknczv4rpevve42E/arcgis/rest/services/CMLUCAinAGOL/FeatureServer
- Layer: `Military Air Space` (`esriGeometryPolygon`)
- Owner: `CDT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
