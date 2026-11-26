# Internet Connectivity

WorldWideView Rust data-source package for `arcgis.2c666ee12ec8.l1`.

ArcGIS FeatureServer layer 'Maximum download speed by block (Ookla® Nov 2022 - Oct 2023)' from 'Internet Connectivity'. Internet connectivity layers include Ookla® Speedtests from November 2022 - October 2023 aggregated to Census Blocks, American Community Survey results about types of computers and internet subscriptions (2021 5-Year), and ISP-reported availability data provided by the FCC (June 2023). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c666ee12ec84fa1b50a15eeeeceb866
- Service: https://services6.arcgis.com/clPWQMwZfdWn4MQZ/arcgis/rest/services/Internet_Connectivity/FeatureServer
- Layer: `Maximum download speed by block (Ookla® Nov 2022 - Oct 2023)` (`esriGeometryPolygon`)
- Owner: `cparkhurst_azgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
