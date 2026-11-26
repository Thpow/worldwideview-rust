# Smitte og vaccine data — kommuner immunitet

WorldWideView Rust data-source package for `arcgis.ab43b4b1e62a.l0`.

ArcGIS FeatureServer layer 'kommuner_immunitet' from 'Smitte og vaccine data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab43b4b1e62a42869f6f2623b879568a
- Service: https://services5.arcgis.com/Hx7l9qUpAnKPyvNz/arcgis/rest/services/DB_immunitet_data_gdb_v2/FeatureServer
- Layer: `kommuner_immunitet` (`esriGeometryPolygon`)
- Owner: `MKTH_SSerumInstitut`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
