# AR Act 1278 Runway Buffer

WorldWideView Rust data-source package for `arcgis.8d60eca5359f.l0`.

ArcGIS FeatureServer layer 'AR_Act_1278_Runway_Buffer' from 'AR Act 1278 Runway Buffer'. A runway safety buffer of 2500 feet based on House Bill 1704, Act 1278 of 1999 to protect the users of public airports by establishing a minimum distance between towers and runways. Title 127, Chapter 117, Subchapter 1 of the Arkansas Code, Section 1 subsection b defines this buffer which includes the runway protection zone and runway safety area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d60eca5359f43d3a3ac01e20dba55bc
- Service: https://services6.arcgis.com/L7G7UyFFygxBTZ4E/arcgis/rest/services/AR_Act_1278_Runway_Buffer/FeatureServer
- Layer: `AR_Act_1278_Runway_Buffer` (`esriGeometryPolygon`)
- Owner: `jfears_fsm_ar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
