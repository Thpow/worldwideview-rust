# US Coast Guard Locations

WorldWideView Rust data-source package for `arcgis.7f07acc7935e.l0`.

ArcGIS FeatureServer layer 'USCoastGuardLocations' from 'USCoastGuardLocations'. US Coast Guard Locations in coastal Massachusetts created for the 2022 edition of the Sea Level Rise and Coastal Flooding Viewer operated by the Massachusetts Office of Coastal Zone Management (CZM).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f07acc7935e4198b7ef48a051887f12
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/USCoastGuardLocations/FeatureServer
- Layer: `USCoastGuardLocations` (`esriGeometryPoint`)
- Owner: `MassCZM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
