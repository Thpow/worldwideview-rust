# Transit Oriented Development

WorldWideView Rust data-source package for `arcgis.904ff9d12714.l0`.

ArcGIS FeatureServer layer 'TransitOrientedDevelopment' from 'Transit Oriented Development'. Areas of parking reform for Transit Oriented Development. Areas within a half mile of a light rail, street car or trolley station.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=904ff9d12714459b887b17750ceeb531
- Service: https://services2.arcgis.com/rwnOSbfKSwyTBcwN/arcgis/rest/services/TransitOrientedDevelopment/FeatureServer
- Layer: `TransitOrientedDevelopment` (`esriGeometryPolygon`)
- Owner: `jeffery.danielson@dallascityhall.com_DallasGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
