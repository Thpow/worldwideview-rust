# TaxParcels public — TaxParcels (pdelaney Esri)

WorldWideView Rust data-source package for `arcgis.8f45864469a2.l0`.

ArcGIS FeatureServer layer 'TaxParcels' from 'TaxParcels_public'. A public view of divisions of land for the sole purposes equitable taxation, combined with assessing and tax information from CAMA and Tax systems.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f45864469a24a5e8eca32c3005d80f2
- Service: https://services1.arcgis.com/WwJAqA4K2ienzdKW/arcgis/rest/services/TaxParcels_public_f4021c87047c48ddbcc4fc6ebb3cf6a7/FeatureServer
- Layer: `TaxParcels` (`esriGeometryPolygon`)
- Owner: `pdelaney_Esri`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
