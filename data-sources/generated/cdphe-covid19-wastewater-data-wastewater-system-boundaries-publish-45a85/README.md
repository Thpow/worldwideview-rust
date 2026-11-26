# CDPHE COVID19 Wastewater Data — wastewater system boundaries publish

WorldWideView Rust data-source package for `arcgis.45a857995424.l0`.

ArcGIS FeatureServer layer 'wastewater_system_boundaries_publish' from 'CDPHE_COVID19_Wastewater_Data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45a857995424460a8d0dd39415b67687
- Service: https://services3.arcgis.com/66aUo8zsujfVXRIT/arcgis/rest/services/CDPHE_COVID19_Wastewater_Data/FeatureServer
- Layer: `wastewater_system_boundaries_publish` (`esriGeometryPolygon`)
- Owner: `CDPHE_wastewater_surv`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
