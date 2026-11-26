# Strong Tropical Storm Force (50 Knots) 5-Day Wind Probability — Forecast Position

WorldWideView Rust data-source package for `arcgis.99f60bc23ebb.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Strong Tropical Storm Force (50 Knots) 5-Day Wind Probability'. This map layer marks the locations that are likely to experience wind speeds of 50 knots (80 kilometers per hour or 57 miles per hour) within the next 5 days. The areas in red have a stronger probability of seeing high winds compared with the places in blue.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99f60bc23ebb483fae2499eb7e107345
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
