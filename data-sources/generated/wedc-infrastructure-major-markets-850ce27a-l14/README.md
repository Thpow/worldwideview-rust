# WEDC Infrastructure — Major Markets

WorldWideView Rust data-source package for `arcgis.850ce27a75d9.l14`.

ArcGIS FeatureServer layer 'Major Markets' from 'WEDC_Infrastructure'. Data used in WEDC's infrastructure story map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=850ce27a75d942bda24fb595d6c996a8
- Service: https://services1.arcgis.com/blRg5afpxSe1ecGt/arcgis/rest/services/WEDC_Infrastructure/FeatureServer
- Layer: `Major Markets` (`esriGeometryPoint`)
- Owner: `compase_UWW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
