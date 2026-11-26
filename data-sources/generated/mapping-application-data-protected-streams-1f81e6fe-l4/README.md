# mapping application data — Protected Streams

WorldWideView Rust data-source package for `arcgis.1f81e6fef244.l4`.

ArcGIS FeatureServer layer 'Protected Streams' from 'mapping_application_data'. Onondaga County Ag Mapper Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1f81e6fef24449cbbaeb6b72f258e9a5
- Service: https://services3.arcgis.com/6QuzuucBh0MLJk7u/arcgis/rest/services/mapping_application_data/FeatureServer
- Layer: `Protected Streams` (`esriGeometryPolyline`)
- Owner: `giovannicolberg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
