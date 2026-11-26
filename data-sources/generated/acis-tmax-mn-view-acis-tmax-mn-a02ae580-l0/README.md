# acis tmax mn view — acis tmax mn

WorldWideView Rust data-source package for `arcgis.a02ae5800eab.l0`.

ArcGIS FeatureServer layer 'acis_tmax_mn' from 'acis_tmax_mn_view'. Maximum daily temp data from weather stations in Minnesota. Data came from the Applied Climate Information System (ACIS). Only includes stations which reported daily max temp data 90% or more days since January 1991.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a02ae5800eab4b2b880e077f2ce54f1f
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/acis_tmax_mn_view/FeatureServer
- Layer: `acis_tmax_mn` (`esriGeometryPoint`)
- Owner: `U-Spatial_HMP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
