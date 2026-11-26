# Auto Theft Open Data

WorldWideView Rust data-source package for `arcgis.95ab41aee168.l0`.

ArcGIS FeatureServer layer 'AUTOTHEFT_OPEN_DATA' from 'Auto Theft Open Data'. Auto Theft occurrences by reported date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95ab41aee16847dba8453bf1688249d6
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/Auto_Theft_Open_Data/FeatureServer
- Layer: `AUTOTHEFT_OPEN_DATA` (`esriGeometryPoint`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
