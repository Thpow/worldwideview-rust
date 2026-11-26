# Rota GIS Layers — Police dept

WorldWideView Rust data-source package for `arcgis.660cdbfedd29.l1`.

ArcGIS FeatureServer layer 'Police_dept' from 'Rota GIS Layers'. An combination of spatial layers representing features on the island of Rota.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=660cdbfedd294b3e8685db2bc3e546da
- Service: https://services.arcgis.com/qchgHH9IIeiivY5M/arcgis/rest/services/RotaGISLayers_WFL/FeatureServer
- Layer: `Police_dept` (`esriGeometryPoint`)
- Owner: `CRMOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
