# FCC Microsoft AHA Map with Buffer3 — AH Aonly Telehealth

WorldWideView Rust data-source package for `arcgis.088f6766a944.l0`.

ArcGIS FeatureServer layer 'AHAonlyTelehealth' from 'FCC Microsoft AHA Map with Buffer3_WFL1'. A map to depict broadband access according to FCC and Microsoft data sources, as well as hospitals utilizing telehealth.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=088f6766a944428ca1b40d85fe538368
- Service: https://services7.arcgis.com/HWz1XuiG9YcPvFV8/arcgis/rest/services/FCC_Microsoft_AHA_Map_with_Buffer3_WFL1/FeatureServer
- Layer: `AHAonlyTelehealth` (`esriGeometryPoint`)
- Owner: `BogulskiCari_UAMSgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
