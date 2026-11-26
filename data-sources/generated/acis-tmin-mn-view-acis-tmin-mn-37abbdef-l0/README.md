# acis tmin mn view — acis tmin mn

WorldWideView Rust data-source package for `arcgis.37abbdef1c25.l0`.

ArcGIS FeatureServer layer 'acis_tmin_mn' from 'acis_tmin_mn_view'. Minimum daily temp data from weather stations in Minnesota. Data came from the Applied Climate Information System (ACIS). Only includes stations which reported daily min temp data 90% or more days since January 1991.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37abbdef1c254e7d8fe14e3426e73720
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/acis_tmin_mn_view/FeatureServer
- Layer: `acis_tmin_mn` (`esriGeometryPoint`)
- Owner: `U-Spatial_HMP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
