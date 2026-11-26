# USA Drought Intensity - Current Conditions — US Drought (bradl456 msugis)

WorldWideView Rust data-source package for `arcgis.ad4e965b2f3f.l2`.

ArcGIS FeatureServer layer 'US_Drought' from 'USA Drought Intensity - Current Conditions'. Current week's data that reveals the extent of drought condition across the United States from the U.S. Drought Monitor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad4e965b2f3f463c9e0d0f6d290daff9
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/US_Drought_Intensity_v1/FeatureServer
- Layer: `US_Drought` (`esriGeometryPolygon`)
- Owner: `bradl456_msugis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
