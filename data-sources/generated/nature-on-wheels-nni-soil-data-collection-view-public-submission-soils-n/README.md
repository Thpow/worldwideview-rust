# Nature on Wheels NNI Soil Data Collection View - Public Submission — Soils NNI Data

WorldWideView Rust data-source package for `arcgis.ab0953e000a3.l0`.

ArcGIS FeatureServer layer 'Soils NNI Data' from 'Nature on Wheels NNI Soil Data Collection View - Public Submission'. Data collection layer enabled for public data collection in Survey123 and add-only privileges. This layer depicts the distribution of non-native invasive (NNI) plant species in park land. It captures species, patch area, patch density, soil pH, soil temperature, soil moisture, and soil compaction.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab0953e000a3489ca475837ca3429bcd
- Service: https://services1.arcgis.com/HbzrdBZjOwNHp70P/arcgis/rest/services/Nature_on_Wheels_NNI_Soil_Data_Collection_View_Public_Submission/FeatureServer
- Layer: `Soils NNI Data` (`esriGeometryPoint`)
- Owner: `tiffany.wu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
