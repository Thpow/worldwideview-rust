# Kankakee Webmap — Hospital

WorldWideView Rust data-source package for `arcgis.a3db9283fad2.l0`.

ArcGIS FeatureServer layer 'HOSPITAL' from 'KANKAKEE_WEBMAP'. City of Kankakee information for residents

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3db9283fad242409e004b7b9dc0c000
- Service: https://services3.arcgis.com/wy9XuByAzgoxTXZK/arcgis/rest/services/KANKAKEE_WEBMAP/FeatureServer
- Layer: `HOSPITAL` (`esriGeometryPoint`)
- Owner: `cityofkankakeeillinois`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
