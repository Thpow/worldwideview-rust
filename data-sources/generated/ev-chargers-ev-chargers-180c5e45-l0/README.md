# EV Chargers

WorldWideView Rust data-source package for `arcgis.180c5e45f7cc.l0`.

ArcGIS FeatureServer layer 'EV_Chargers' from 'EV_Chargers'. A file containg the locations of existing/approved electric vehichle charging stations and sites ready for charging station intallation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=180c5e45f7cc42af87d8c160d1a65c0c
- Service: https://services1.arcgis.com/nry3yyvaEfskMEXA/arcgis/rest/services/EV_Chargers/FeatureServer
- Layer: `EV_Chargers` (`esriGeometryPoint`)
- Owner: `tjarrell_apexnc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
