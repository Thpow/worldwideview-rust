# AWF addition to VNP — Serena Land

WorldWideView Rust data-source package for `arcgis.f227e6cdf064.l29`.

ArcGIS FeatureServer layer 'Serena_Land' from 'AWF addition to VNP'. AWF purchase of Serena land added to Volcans NP in Rwanda. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f227e6cdf064418499cf7810a6c726ae
- Service: https://services2.arcgis.com/wwKl7HyGwhVWeWyy/arcgis/rest/services/AWF_addition_to_VNP/FeatureServer
- Layer: `Serena_Land` (`esriGeometryPolygon`)
- Owner: `dgwilliams`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
