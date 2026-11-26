# TOS Water View Layer — Fire Hydrant

WorldWideView Rust data-source package for `arcgis.e74e1e66b3a6.l0`.

ArcGIS FeatureServer layer 'Fire_Hydrant' from 'TOS_Water_View_Layer'. Town of Schererville Water Utilities view layer. These layers are being continuously updated with all aspects of our "water" utilities such as fire hydrants and water main lines.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e74e1e66b3a64c048c8f65f3275d30bc
- Service: https://services5.arcgis.com/X3CQRasqw9e2V7ws/arcgis/rest/services/TOS_Water_View_Layer/FeatureServer
- Layer: `Fire_Hydrant` (`esriGeometryPoint`)
- Owner: `ScherervilleIN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
