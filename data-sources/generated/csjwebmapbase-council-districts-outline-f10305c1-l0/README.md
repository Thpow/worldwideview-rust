# CSJ Web Map Base — Council Districts Outline

WorldWideView Rust data-source package for `arcgis.f10305c1dd82.l0`.

ArcGIS FeatureServer layer 'Council Districts Outline' from 'CSJWebMapBase'. Zoom dependent city council district buffers and city limit boundary mask

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f10305c1dd8248aab78e4a2e1510f8d2
- Service: https://services.arcgis.com/6kSayNlqm3HvsYZ8/arcgis/rest/services/CSJWebMapBase/FeatureServer
- Layer: `Council Districts Outline` (`esriGeometryPolygon`)
- Owner: `sanjose`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
