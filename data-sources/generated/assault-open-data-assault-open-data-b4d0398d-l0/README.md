# Assault Open Data

WorldWideView Rust data-source package for `arcgis.b4d0398d37eb.l0`.

ArcGIS FeatureServer layer 'ASSAULT_OPEN_DATA' from 'Assault Open Data'. Assault occurrences by reported date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4d0398d37eb4aa184065ed625ddb922
- Service: https://services.arcgis.com/S9th0jAJ7bqgIRjw/arcgis/rest/services/Assault_Open_Data/FeatureServer
- Layer: `ASSAULT_OPEN_DATA` (`esriGeometryPoint`)
- Owner: `TorontoPoliceService`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
