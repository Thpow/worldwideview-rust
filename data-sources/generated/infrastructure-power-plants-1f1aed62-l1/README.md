# Infrastructure — Power Plants

WorldWideView Rust data-source package for `arcgis.1f1aed62c0a7.l1`.

ArcGIS FeatureServer layer 'Power Plants' from 'Infrastructure'. A service to be used in the UDOD renewable energy web map app

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1f1aed62c0a74016a706a6c951c2987c
- Service: https://services.arcgis.com/ZzrwjTRez6FJiOq4/arcgis/rest/services/Infrastructure/FeatureServer
- Layer: `Power Plants` (`esriGeometryPoint`)
- Owner: `gordondouglass`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
