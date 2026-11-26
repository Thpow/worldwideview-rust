# Homicides Open Data (ASR-RC-TBL-002) — Homicide OPEN DATA

WorldWideView Rust data-source package for `arcgis.d96bf5b67c1c.l0`.

ArcGIS FeatureServer layer 'HOMICIDE_OPEN_DATA' from 'Homicides Open Data (ASR-RC-TBL-002)'. Homicide occurrences by reported date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d96bf5b67c1c49879f354dad51cf81f9
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/Homicides_Open_Data_ASR_RC_TBL_002/FeatureServer
- Layer: `HOMICIDE_OPEN_DATA` (`esriGeometryPoint`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
