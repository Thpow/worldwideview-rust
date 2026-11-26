# Soil Sensor Site Visit Logbook fieldworker — survey

WorldWideView Rust data-source package for `arcgis.a09dd95300b4.l0`.

ArcGIS FeatureServer layer 'survey' from 'Soil Sensor Site Visit Logbook_fieldworker'. A site visit evaluation of 'completed' and 'to be completed' tasks and maintenance of soil sensors at USDA-ARS Grazinglands Research Lab.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a09dd95300b44a25877eef4410f7b94f
- Service: https://services1.arcgis.com/SyUSN23vOoYdfLC8/arcgis/rest/services/survey123_6482135cef344e8791683e125672ddc3_fieldworker/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `tyler.selvey_USDAARS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
