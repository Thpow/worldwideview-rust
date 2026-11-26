# Hospitals RAPT — Hospitals

WorldWideView Rust data-source package for `arcgis.c4b621eb03ca.l6`.

ArcGIS FeatureServer layer 'Hospitals' from 'Hospitals RAPT'. This feature class/shapefile contains Hospitals derived from various sources (refer SOURCE field) for the Homeland Infrastructure Foundation-Level Data (HIFLD) database.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4b621eb03ca4f78a05d9063629e98bf
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/Hospitals_RAPT/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `FEMA_HQ_Preparedness_NIC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
