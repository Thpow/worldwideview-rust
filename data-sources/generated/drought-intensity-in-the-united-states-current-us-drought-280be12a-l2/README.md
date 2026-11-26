# Drought Intensity in the United States (Current) — US Drought (1867714 CAL)

WorldWideView Rust data-source package for `arcgis.280be12a024b.l2`.

ArcGIS FeatureServer layer 'US_Drought' from 'Drought Intensity in the United States (Current)'. A drought is a natural hazard and a normal part of climate variability characterized by an extended period of dryness or a deficiency or lack of precipitation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=280be12a024b477892e18c38fd25592f
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/US_Drought_Intensity_v1/FeatureServer
- Layer: `US_Drought` (`esriGeometryPolygon`)
- Owner: `1867714_CAL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
