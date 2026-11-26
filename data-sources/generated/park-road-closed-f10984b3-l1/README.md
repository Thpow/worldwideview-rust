# Park — Road Closed

WorldWideView Rust data-source package for `arcgis.f10984b3d013.l1`.

ArcGIS FeatureServer layer 'Road Closed' from 'Park'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f10984b3d0134530be7606d5337eedc0
- Service: https://services1.arcgis.com/yznraL2FyB2Sm732/arcgis/rest/services/Park/FeatureServer
- Layer: `Road Closed` (`esriGeometryMultipoint`)
- Owner: `trey.olson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
