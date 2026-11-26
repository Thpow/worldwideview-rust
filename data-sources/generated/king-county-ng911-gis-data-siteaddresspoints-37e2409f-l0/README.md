# King County NG911 GIS Data — Site Address Points

WorldWideView Rust data-source package for `arcgis.37e2409ff492.l0`.

ArcGIS FeatureServer layer 'SiteAddressPoints' from 'King_County_NG911_GIS_Data'. Authoritative King County Site/Structure Address Point and Road Centerline data for NG9-1-1 emergency call routing, maintained per the NENA GIS Data Model standard. Refreshed regularly; for viewing and download only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37e2409ff49245b1abdd314ed56ff4e4
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/SiteAddressPoints_Distribution/FeatureServer
- Layer: `SiteAddressPoints` (`esriGeometryPoint`)
- Owner: `torresev_kingcounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
