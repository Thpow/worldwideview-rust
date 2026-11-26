# WV EFire InFORM view — Origins

WorldWideView Rust data-source package for `arcgis.5bb2df29ea6d.l0`.

ArcGIS FeatureServer layer 'Origins' from 'WV_EFire_InFORM_view'. EFire 2.0 production using InFORM/NIFC data fields and choicelists for reporting wildfire, false alarm and RX burns, and fire perimeters. NOTE: Some perimeters may only be the private land portion as the WVDOF is required to only report the private land portion of a fire perimeter and the public land steward is require to map and report the public 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5bb2df29ea6d4d678da83bf8761c6dff
- Service: https://services6.arcgis.com/iQxzOWEp1MXm2FTa/arcgis/rest/services/WV_EFire_InFORM_view/FeatureServer
- Layer: `Origins` (`esriGeometryPoint`)
- Owner: `a052881@wv.gov_WVDOF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
