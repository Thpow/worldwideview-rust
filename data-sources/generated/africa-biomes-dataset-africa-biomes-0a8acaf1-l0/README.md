# Africa Biomes Dataset — Africa Biomes

WorldWideView Rust data-source package for `arcgis.0a8acaf18f6d.l0`.

ArcGIS FeatureServer layer 'Africa_Biomes' from 'Africa Biomes Dataset'. Biomes are distinct biological communities (collection of plants and animals) that have formed in response to a shared physical climate. They are distinguished by characteristic temperatures and amount of precipitation. This map shows the geographic distribution of the eleven major terrestrial biomes found in Africa (out of 14 worldwide). It shows 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a8acaf18f6d46a8b1226e98b2907af9
- Service: https://services6.arcgis.com/zOnyumh63cMmLBBH/arcgis/rest/services/Africa_Biomes/FeatureServer
- Layer: `Africa_Biomes` (`esriGeometryPolygon`)
- Owner: `rcmrd_online`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
