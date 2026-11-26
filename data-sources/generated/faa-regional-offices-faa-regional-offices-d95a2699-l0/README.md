# FAA Regional Offices

WorldWideView Rust data-source package for `arcgis.d95a2699fb7b.l0`.

ArcGIS FeatureServer layer 'FAA Regional Offices' from 'FAA Regional Offices'. The FAA Regions act as a link between the national level and the local level, assisting in addressing the needs and concerns of regional employees, state aviation officials, local congressional offices, aviation stakeholders, and the public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d95a2699fb7b4588af1d4175d2c2450d
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_DOT_FAA_Regional_Offices/FeatureServer
- Layer: `FAA Regional Offices` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
