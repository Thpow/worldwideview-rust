# PW Streets Public Viewer — Roads Centerline

WorldWideView Rust data-source package for `arcgis.e775faa7c2e6.l0`.

ArcGIS FeatureServer layer 'Roads Centerline' from 'PW Streets Public Viewer'. This a roads layer for Gig Harbor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e775faa7c2e64a6f8556c639a48714b0
- Service: https://services3.arcgis.com/FjNT4j1knnY5Wsw5/arcgis/rest/services/Streets_VIEW/FeatureServer
- Layer: `Roads Centerline` (`esriGeometryPolyline`)
- Owner: `simmonsm_GigHarbor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
