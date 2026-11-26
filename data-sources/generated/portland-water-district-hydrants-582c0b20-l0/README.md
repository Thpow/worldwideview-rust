# Portland Water District — Hydrants

WorldWideView Rust data-source package for `arcgis.582c0b20dd47.l0`.

ArcGIS FeatureServer layer 'Hydrants' from 'Portland_Water_District'. Portland Water District data for Town of Gorham, Maine.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=582c0b20dd47472b8fc27b7ac1544530
- Service: https://services2.arcgis.com/WhX8lGSdDIPBmcvx/arcgis/rest/services/Portland_Water_District/FeatureServer
- Layer: `Hydrants` (`esriGeometryPoint`)
- Owner: `GorhamSWCOfficer`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
