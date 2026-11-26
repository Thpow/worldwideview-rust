# Idaho Recreation Trails — Points of Interest

WorldWideView Rust data-source package for `arcgis.5a08280a853b.l130`.

ArcGIS FeatureServer layer 'Points of Interest' from 'Idaho Recreation Trails'. Geographic data service underlying Idaho Trails Experience web app, & consumable REST endpoint service. Comprehensive, unified presentation of geodata for trail opportunities throughout the State of Idaho irrespective of land manager jurisdiction and authoritative data source. Core layer of this Feature Service is the Idaho Routes layer of roads an

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a08280a853b41b69115a3fc0abbd2bc
- Service: https://services1.arcgis.com/CNPdEkvnGl65jCX8/arcgis/rest/services/Idaho_Recreation_Trails/FeatureServer
- Layer: `Points of Interest` (`esriGeometryPoint`)
- Owner: `aernst_idpr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
