# Airports Hosted — Airports

WorldWideView Rust data-source package for `arcgis.b9678379fa7e.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Airports Hosted'. Name, location, use, and elevation of the various public and private airports in Lake County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b9678379fa7e4d1488ac1ea1dee130be
- Service: https://services1.arcgis.com/7LNyA2emK1umjjot/arcgis/rest/services/Airports_Hosted/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `LCGISAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
