# ACI Potatoes 2022 AAFC — ACI 2022 Potatoes

WorldWideView Rust data-source package for `arcgis.a8f161bb593b.l0`.

ArcGIS FeatureServer layer 'ACI_2022_Potatoes' from 'ACI Potatoes 2022 AAFC'. Potatoes data from 2022 Annual Crop Inventory. Data source: Annual Crop Inventory 2022, Agriculture and AgriFood Canada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8f161bb593b4cc08dfa41e6f4833739
- Service: https://services1.arcgis.com/pbmLC0kii9WWwA29/arcgis/rest/services/ACI_Potatoes_2022_AAFC/FeatureServer
- Layer: `ACI_2022_Potatoes` (`esriGeometryPoint`)
- Owner: `OMAFRAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
