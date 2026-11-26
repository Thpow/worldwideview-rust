# SCMF Projects — Fence Repairs

WorldWideView Rust data-source package for `arcgis.0b00ad50d602.l4`.

ArcGIS FeatureServer layer 'Fence Repairs' from 'SCMF Projects'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b00ad50d602487ebec45aa300f7fe75
- Service: https://services.arcgis.com/drt5IhKlcErUqeaF/arcgis/rest/services/SCMF_Projects/FeatureServer
- Layer: `Fence Repairs` (`esriGeometryPoint`)
- Owner: `trailsfoundation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
