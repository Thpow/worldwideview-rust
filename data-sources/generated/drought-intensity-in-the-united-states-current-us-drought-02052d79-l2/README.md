# Drought Intensity in the United States (Current) — US Drought

WorldWideView Rust data-source package for `arcgis.02052d791c5d.l2`.

ArcGIS FeatureServer layer 'US_Drought' from 'Drought Intensity in the United States (Current)'. A drought is a natural hazard and a normal part of climate variability characterized by an extended period of dryness or a deficiency or lack of precipitation. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02052d791c5d4e64b358efd077bb9562
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/US_Drought_Intensity_v1/FeatureServer
- Layer: `US_Drought` (`esriGeometryPolygon`)
- Owner: `elizabethschoder_CWCB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
