# Human Service Resource — Fairfax Service Points Updated

WorldWideView Rust data-source package for `arcgis.850356301ffe.l0`.

ArcGIS FeatureServer layer 'Fairfax_Service_Points_Updated' from 'Human Service Resource '. The Human Services Resource is a map layer that contains information on thousands of nonprofit and government services available to Fairfax County residents. A small number of private providers of professional services, such as doctors, therapists, etc., are included but only if they provide a unique service and accept Medicaid payment. The primary

- ArcGIS item: https://www.arcgis.com/home/item.html?id=850356301ffe4c268fc621003c5ad24f
- Service: https://services1.arcgis.com/ioennV6PpG5Xodq0/arcgis/rest/services/Human_Service_Resources/FeatureServer
- Layer: `Fairfax_Service_Points_Updated` (`esriGeometryPoint`)
- Owner: `FX.HSRG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
