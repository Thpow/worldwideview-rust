# TxDOT Seaports — Seaport

WorldWideView Rust data-source package for `arcgis.595556c111e1.l0`.

ArcGIS FeatureServer layer 'Seaport' from 'TxDOT Seaports'. TxDOT's point layer of general seaport locations in the state of Texas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=595556c111e14519be70b955e10aa8ff
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/TxDOT_Seaports/FeatureServer
- Layer: `Seaport` (`esriGeometryPoint`)
- Owner: `MRD_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
