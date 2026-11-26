# Boat Ramps — Boat Ramps and Launches

WorldWideView Rust data-source package for `arcgis.1a637f121f3a.l0`.

ArcGIS FeatureServer layer 'Boat Ramps and Launches' from 'Boat Ramps'. Location of motorized and non-motorized public boat launches within Seattle Parks and Recreation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a637f121f3a4ddc8f90c851ad9b227c
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Boat_Ramps/FeatureServer
- Layer: `Boat Ramps and Launches` (`esriGeometryPoint`)
- Owner: `SeattleParks_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
