# OPD Calls — Crimes

WorldWideView Rust data-source package for `arcgis.c4423244fe99.l0`.

ArcGIS FeatureServer layer 'Crimes' from 'OPD Calls'. Layer used to track crimes and Display them to the Public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4423244fe99482cbba546a96cb77611
- Service: https://services1.arcgis.com/FxsZDd9jOLijkyzz/arcgis/rest/services/Crimes/FeatureServer
- Layer: `Crimes` (`esriGeometryPoint`)
- Owner: `GISAdmin_Oshkosh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
