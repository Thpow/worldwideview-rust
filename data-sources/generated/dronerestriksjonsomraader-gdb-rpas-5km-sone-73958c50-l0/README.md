# Dronerestriksjonsomraader — RPAS 5km sone

WorldWideView Rust data-source package for `arcgis.73958c508001.l0`.

ArcGIS FeatureServer layer 'RPAS_5km_sone' from 'Dronerestriksjonsomraader_gdb'. Dronerestriksjonsområder

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73958c5080014fe89698508262b844cb
- Service: https://services-eu1.arcgis.com/WCiVfG6duh6vR43N/arcgis/rest/services/Dronerestriksjonsomraader_gdb/FeatureServer
- Layer: `RPAS_5km_sone` (`esriGeometryPolygon`)
- Owner: `AvinorSuperbruker`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
