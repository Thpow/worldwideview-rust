# Bicycle Thefts Open Data — Biketheft OPEN DATA

WorldWideView Rust data-source package for `arcgis.a89d10d5e284.l0`.

ArcGIS FeatureServer layer 'BIKETHEFT_OPEN_DATA' from 'Bicycle Thefts Open Data'. Bicycle Theft occurrences by reported date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a89d10d5e28444ceb0c8d1d4c0ee39cc
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/Bicycle_Thefts_Open_Data/FeatureServer
- Layer: `BIKETHEFT_OPEN_DATA` (`esriGeometryPoint`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
