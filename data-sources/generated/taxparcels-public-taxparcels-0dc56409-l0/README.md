# TaxParcels public — TaxParcels

WorldWideView Rust data-source package for `arcgis.0dc5640998ac.l0`.

ArcGIS FeatureServer layer 'TaxParcels' from 'TaxParcels_public'. A public view of divisions of land for the sole purposes equitable taxation, combined with assessing and tax information from CAMA and Tax systems.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0dc5640998ac4eedbe04b369cf4273c0
- Service: https://services3.arcgis.com/axQ4OCSpcxALIQsV/arcgis/rest/services/TaxParcels_public_fe5f2d9e59ab45f7a4b4f83eccfde614/FeatureServer
- Layer: `TaxParcels` (`esriGeometryPolygon`)
- Owner: `BurkeNCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
