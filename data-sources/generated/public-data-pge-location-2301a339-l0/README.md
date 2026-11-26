# Public Data — PGE Location

WorldWideView Rust data-source package for `arcgis.2301a33906e0.l0`.

ArcGIS FeatureServer layer 'PGE Location' from 'Public_Data'. Portland General Electric data published weekly for public consumption.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2301a33906e04121872e802e4bafe00f
- Service: https://services6.arcgis.com/eqsXlDArbs19VWhn/arcgis/rest/services/Public_Data/FeatureServer
- Layer: `PGE Location` (`esriGeometryPoint`)
- Owner: `PGE_PublicData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
