# FinalMap — Fire CoralGables

WorldWideView Rust data-source package for `arcgis.24649601ff08.l0`.

ArcGIS FeatureServer layer 'Fire_CoralGables' from 'FinalMap_WFL1'. This Should have all the feature layers that we need in order to show all of the maps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24649601ff084c73a79cd3a1f257aa59
- Service: https://services1.arcgis.com/B4MnusZHL3vmqU3t/arcgis/rest/services/FinalMap_WFL1/FeatureServer
- Layer: `Fire_CoralGables` (`esriGeometryPoint`)
- Owner: `dar228_UMiami`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
