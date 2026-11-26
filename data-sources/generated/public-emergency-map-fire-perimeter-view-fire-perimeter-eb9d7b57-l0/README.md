# Public Emergency Map Fire Perimeter View — Fire Perimeter

WorldWideView Rust data-source package for `arcgis.eb9d7b57d5e0.l0`.

ArcGIS FeatureServer layer 'Fire Perimeter' from 'Public Emergency Map Fire Perimeter View'. The impact area for an emergency wildfire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb9d7b57d5e04b06a34a212765c5a17d
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Public_Emergency_Map_Fire_Perimeter_View/FeatureServer
- Layer: `Fire Perimeter` (`esriGeometryPolygon`)
- Owner: `laco_eoc_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
