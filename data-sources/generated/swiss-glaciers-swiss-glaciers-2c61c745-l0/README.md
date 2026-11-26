# Swiss glaciers

WorldWideView Rust data-source package for `arcgis.2c61c7459cfb.l0`.

ArcGIS FeatureServer layer 'Swiss_glaciers' from 'Swiss glaciers'. As of June 30th 2017, this layer shows the extent and number of glaciers in Switzerland - named or otherwise.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c61c7459cfb42ab8895ee97a6cc84bc
- Service: https://services.arcgis.com/XSeYKQzfXnEgju9o/arcgis/rest/services/Swiss_glaciers/FeatureServer
- Layer: `Swiss_glaciers` (`esriGeometryPolygon`)
- Owner: `Katie_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
