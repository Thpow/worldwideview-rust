# Historic Utah Wildfire Perimeters

WorldWideView Rust data-source package for `arcgis.5c06b2ab0a85.l0`.

ArcGIS FeatureServer layer 'Fire_Perimeters_Utah_1999_to_2020' from 'Historic Utah Wildfire Perimeters: 1999 to 2020'. Historic fire perimeters in Utah: 1999 to 2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c06b2ab0a854d6db2569287b57dbbab
- Service: https://services.arcgis.com/ZzrwjTRez6FJiOq4/arcgis/rest/services/Fire_Perimeters_1999_to_2019/FeatureServer
- Layer: `Fire_Perimeters_Utah_1999_to_2020` (`esriGeometryPolygon`)
- Owner: `FireFFSL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
