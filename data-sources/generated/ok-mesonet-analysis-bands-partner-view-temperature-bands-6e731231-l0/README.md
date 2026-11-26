# OK Mesonet Analysis Bands (Partner View) — Temperature Bands

WorldWideView Rust data-source package for `arcgis.6e731231c254.l0`.

ArcGIS FeatureServer layer 'Temperature Bands' from 'OK Mesonet Analysis Bands (Partner View)'. Partner view of the Oklahoma Mesonet analysis bands (temperature, dew point, dew point depression, altimeter pressure). Opens without a sign-in prompt in public maps; data appears only for signed-in partner accounts on the access list.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e731231c2544f0aa44e570c674fe0d5
- Service: https://services9.arcgis.com/QeqGrHRDFO8mPwTf/arcgis/rest/services/OK_Mesonet_Analysis_Bands_Partner_View/FeatureServer
- Layer: `Temperature Bands` (`esriGeometryPolygon`)
- Owner: `sitrm_osdh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
