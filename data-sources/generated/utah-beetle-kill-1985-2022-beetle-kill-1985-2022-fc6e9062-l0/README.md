# Utah Beetle Kill 1985 - 2022

WorldWideView Rust data-source package for `arcgis.fc6e9062f27d.l0`.

ArcGIS FeatureServer layer 'Beetle Kill 1985-2022' from 'Utah Beetle Kill 1985 - 2022'. To provide a single, consistent source for all aerially detected insect, disease, and abiotic forest damage data to facilitate national and multi-regional reporting of damage for both Forest Health Monitoring and Forest Health Protection in Utah.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc6e9062f27d4e7393ce07f5459ea5dd
- Service: https://services.arcgis.com/ZzrwjTRez6FJiOq4/arcgis/rest/services/ADS_FFSL_Merged_Beetle_Kill/FeatureServer
- Layer: `Beetle Kill 1985-2022` (`esriGeometryPolygon`)
- Owner: `ForestryFFSL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
