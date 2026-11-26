# SNAP Clients

WorldWideView Rust data-source package for `arcgis.d62dd67e4fe5.l0`.

ArcGIS FeatureServer layer 'SNAP_Clients' from 'SNAP_Clients'. SNAP Clients by Municipality. Data provided by the Department of Transitional Assistance as of September 2025. Population data sourced from the 2020 US Census.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d62dd67e4fe54bd7acb717d72df97f49
- Service: https://services1.arcgis.com/hGdibHYSPO59RG1h/arcgis/rest/services/SNAP_Clients/FeatureServer
- Layer: `SNAP_Clients` (`esriGeometryPolygon`)
- Owner: `MassGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
