# USVI Flooding Risk — Electrical Substations

WorldWideView Rust data-source package for `arcgis.3b383d498cae.l15970`.

ArcGIS FeatureServer layer 'Electrical Substations' from 'USVI Flooding Risk_WFL1'. This map shows the rainfall and coastal flooding risk in the USVI

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b383d498cae464992304e91e8fdfd99
- Service: https://services1.arcgis.com/s7sf6tjwacbC63i1/arcgis/rest/services/USVI_Flooding_Risk_WFL1/FeatureServer
- Layer: `Electrical Substations` (`esriGeometryPoint`)
- Owner: `gregory.guannel_uvigeocas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
