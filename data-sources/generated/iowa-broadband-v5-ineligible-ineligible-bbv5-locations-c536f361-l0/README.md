# Iowa Broadband Ineligible — Ineligible BBv5 Locations

WorldWideView Rust data-source package for `arcgis.c536f361b586.l0`.

ArcGIS FeatureServer layer 'Ineligible BBv5 Locations' from 'Iowa_Broadband_v5_Ineligible'. Broadband v5 locations, ITQ eligibility and providers, Ineligible locations due to down/upload speeds greater than or equal to 100/20 mbps and/or State of Iowa or Federal Broadband Incentives. Data valid for Community ITQ-Geographic Area of Concern Application Process.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c536f361b58647a09cec0a87af98188c
- Service: https://services.arcgis.com/vPD5PVLI6sfkZ5E4/arcgis/rest/services/Iowa_Broadband_v5_Ineligible/FeatureServer
- Layer: `Ineligible BBv5 Locations` (`esriGeometryPoint`)
- Owner: `pwilkebrown_iowa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
