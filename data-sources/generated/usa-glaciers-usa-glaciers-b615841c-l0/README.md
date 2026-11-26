# USA Glaciers

WorldWideView Rust data-source package for `arcgis.b615841ca0a5.l0`.

ArcGIS FeatureServer layer 'USA_Glaciers' from 'USA Glaciers'. The purpose of this project is to collect and distribute data on the glaciers of the American West, exclusive of Alaska.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b615841ca0a54601b774a7bcadd908ad
- Service: https://services.arcgis.com/RuMxwoJBLS7erjQj/arcgis/rest/services/USA_Glaciers/FeatureServer
- Layer: `USA_Glaciers` (`esriGeometryPolygon`)
- Owner: `kkeranen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
