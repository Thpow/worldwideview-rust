# Texas Border Crossings — TxDOT Border Crossings

WorldWideView Rust data-source package for `arcgis.0a505daccfec.l0`.

ArcGIS FeatureServer layer 'TxDOT_Border_Crossings' from 'Texas Border Crossings'. Bridge and border crossing points that connect Texas and Mexico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a505daccfec40feb5b4aa9cec9b810b
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/TxDOT_Border_Crossings/FeatureServer
- Layer: `TxDOT_Border_Crossings` (`esriGeometryPoint`)
- Owner: `TXDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
