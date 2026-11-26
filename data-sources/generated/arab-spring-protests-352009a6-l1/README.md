# Arab Spring — Protests

WorldWideView Rust data-source package for `arcgis.352009a61dd3.l1`.

ArcGIS FeatureServer layer 'Protests' from 'Arab_Spring'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=352009a61dd34263916635b8633869d6
- Service: https://services2.arcgis.com/OPBDDktsPZ4DVPSk/arcgis/rest/services/Arab_Spring/FeatureServer
- Layer: `Protests` (`esriGeometryPolygon`)
- Owner: `pragis_hasuniversity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
