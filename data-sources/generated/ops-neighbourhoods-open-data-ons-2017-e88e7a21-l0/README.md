# OPS Neighbourhoods Open Data — ONS 2017

WorldWideView Rust data-source package for `arcgis.e88e7a21018a.l0`.

ArcGIS FeatureServer layer 'ONS_2017' from 'OPS Neighbourhoods Open Data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e88e7a21018a4038a3be758e5f947dde
- Service: https://services7.arcgis.com/2vhcNzw0NfUwAD3d/arcgis/rest/services/ONS_2017/FeatureServer
- Layer: `ONS_2017` (`esriGeometryPolygon`)
- Owner: `OttawaPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
