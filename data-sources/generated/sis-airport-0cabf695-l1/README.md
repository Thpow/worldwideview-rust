# SIS — Airport

WorldWideView Rust data-source package for `arcgis.0cabf695b881.l1`.

ArcGIS FeatureServer layer 'Airport' from 'SIS'. NFTPO SIS Infrastructure

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0cabf695b8814c628d8fd2cc5989fd8b
- Service: https://services7.arcgis.com/gIk3Xq8vR42HpFyW/arcgis/rest/services/SIS/FeatureServer
- Layer: `Airport` (`esriGeometryPoint`)
- Owner: `clarkletter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
