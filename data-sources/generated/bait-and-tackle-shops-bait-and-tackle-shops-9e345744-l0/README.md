# Bait and Tackle Shops

WorldWideView Rust data-source package for `arcgis.9e345744b614.l0`.

ArcGIS FeatureServer layer 'Bait_and_Tackle_Shops' from 'Bait and Tackle Shops'. This layer provides the locations of bait and tackle shops in the state of Connecticut. Recommended zoom scales 1:5,000 - 1:500,000.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9e345744b6144db789248017e1a4c025
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/Bait_and_Tackle_Shops/FeatureServer
- Layer: `Bait_and_Tackle_Shops` (`esriGeometryPoint`)
- Owner: `Jacque.Benway_CTDEEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
