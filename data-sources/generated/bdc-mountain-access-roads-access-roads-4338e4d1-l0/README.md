# BDC-Mountain Access Roads

WorldWideView Rust data-source package for `arcgis.4338e4d1ca0b.l0`.

ArcGIS FeatureServer layer 'Access Roads' from 'BDC-Mountain Access Roads'. Access Roads

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4338e4d1ca0b441d9ec734589ff6f13a
- Service: https://services2.arcgis.com/UipGMR3ICqa7CzPN/arcgis/rest/services/AccessRoads/FeatureServer
- Layer: `Access Roads` (`esriGeometryPolyline`)
- Owner: `sperez@confire.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
