# Queensland Parks Fire History — Burnt Areas

WorldWideView Rust data-source package for `arcgis.a0c6ac4bfb32.l0`.

ArcGIS FeatureServer layer 'Burnt Areas' from 'Queensland Parks Fire History'. This dataset shows the history of fires and other treatments (e.g. mechanical treatments such as mowing, slashing and vegetation clearing) and active fires and treatments. It includes both planned burns and wildfires.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0c6ac4bfb32471ba576bc2db0814abe
- Service: https://spatial-gis.information.qld.gov.au/arcgis/rest/services/Environment/ParksFireHistory/FeatureServer
- Layer: `Burnt Areas` (`esriGeometryPolygon`)
- Owner: `Spatial.Services_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
