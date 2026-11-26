# TaxParcels public — TaxParcels (meckgov)

WorldWideView Rust data-source package for `arcgis.e0e9048345c9.l0`.

ArcGIS FeatureServer layer 'TaxParcels' from 'TaxParcels_public'. A public view of divisions of land for the sole purposes equitable taxation, combined with assessing and tax information from CAMA and Tax systems.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0e9048345c94ad98c825faace2f596d
- Service: https://services.arcgis.com/BWD3gDuaqc7SQmy7/arcgis/rest/services/TaxParcels_public_b4866785628d4f8d832dce3718f3997c/FeatureServer
- Layer: `TaxParcels` (`esriGeometryPolygon`)
- Owner: `meckgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
