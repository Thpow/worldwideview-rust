# Trout Stocked Waterbodies — Trout Stocked Centroids

WorldWideView Rust data-source package for `arcgis.e932eee345a5.l1`.

ArcGIS FeatureServer layer 'Trout Stocked Centroids' from 'Trout Stocked Waterbodies'. Trout Stocking Waterbodies for the trout stocking map. This represents all of the waterbodies that could be stocked.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e932eee345a54fe59a34b10192ed10ac
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/Trout_Stocking_Waterbodies_ALL/FeatureServer
- Layer: `Trout Stocked Centroids` (`esriGeometryPoint`)
- Owner: `dszczebak`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
