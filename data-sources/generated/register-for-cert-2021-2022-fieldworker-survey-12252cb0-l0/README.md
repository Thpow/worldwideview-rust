# survey (OaklandGIS)

WorldWideView Rust data-source package for `arcgis.12252cb0fcc6.l0`.

ArcGIS FeatureServer layer 'survey' from 'Register for CERT [2021 & 2022]_fieldworker'. How we respond to emergencies has changed. In order to make sure that we are employing the most current and best practices, the City of Oakland has decided to expand the existing CORE Program by offering CERT training. Upon completing the CERT training course, participants should be able to take the necessary steps to safely secure themselves and t

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12252cb0fcc640de833b19ade3a72a13
- Service: https://services.arcgis.com/9tC74aDHuml0x5Yz/arcgis/rest/services/survey123_1e903567facd4842bfa80b1139c34826_fieldworker/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `OaklandGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
