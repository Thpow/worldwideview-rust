# Wards (shreyes.shiv vaughan)

WorldWideView Rust data-source package for `arcgis.b8f3327011d5.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Wards'. Wards represent the division of municipalities into areas for election purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8f3327011d54dc1b9f624d9b57c076f
- Service: https://services2.arcgis.com/9LnN9037wYhPG904/arcgis/rest/services/Wards/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `shreyes.shiv_vaughan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
