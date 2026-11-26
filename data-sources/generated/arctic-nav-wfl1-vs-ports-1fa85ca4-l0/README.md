# Arctic Nav — VS Ports

WorldWideView Rust data-source package for `arcgis.1fa85ca4a455.l0`.

ArcGIS FeatureServer layer 'VS_Ports' from 'Arctic_Nav_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1fa85ca4a4554c39b3e7970d17af6364
- Service: https://services.arcgis.com/oEazpvC7G00gPDRM/arcgis/rest/services/Arctic_Nav_WFL1/FeatureServer
- Layer: `VS_Ports` (`esriGeometryPoint`)
- Owner: `wgallier_southcarolina`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
