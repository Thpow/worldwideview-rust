# US Wind Farms In Depth

WorldWideView Rust data-source package for `arcgis.1f5af355b384.l0`.

ArcGIS FeatureServer layer 'US_Wind_Farms_In_Depth' from 'US Wind Farms In Depth'. This is an inventory of all current operating and proposed wind farms in the continental US.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1f5af355b38446c287d21eb963948ba9
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/US_Wind_Farms_In_Depth/FeatureServer
- Layer: `US_Wind_Farms_In_Depth` (`esriGeometryPoint`)
- Owner: `maps_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
