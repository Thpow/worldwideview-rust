# TxDOT Bridges: Bridges

WorldWideView Rust data-source package for `arcgis.83af0d2957ca.l0`.

ArcGIS FeatureServer layer 'Bridges' from 'TxDOT Bridges'. A statewide point dataset of Bridge locations maintained by the Bridge Division of TxDOT. Data includes both On-system and Off-system bridges from the statewide asset inventory database with all National Bridge Inspection (NBI) data fields included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83af0d2957ca4c2eb340e4bd04a1046f
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/TxDOT_Bridges/FeatureServer
- Layer: `Bridges` (`esriGeometryPoint`)
- Owner: `BRG_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
