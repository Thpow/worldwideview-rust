# USA Drought Intensity - Current Conditions — US Drought

WorldWideView Rust data-source package for `arcgis.398675e883f8.l2`.

ArcGIS FeatureServer layer 'US_Drought' from 'USA Drought Intensity - Current Conditions'. Current week's data that reveals the extent of drought condition across the United States from the U.S. Drought Monitor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=398675e883f840d9b0d098b75bd0b8d5
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/US_Drought_Intensity_v1/FeatureServer
- Layer: `US_Drought` (`esriGeometryPolygon`)
- Owner: `rhunter429@gmail.com_msugis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
