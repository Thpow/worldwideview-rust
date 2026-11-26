# Culverts (Portal) — Culverts

WorldWideView Rust data-source package for `arcgis.e4da83ee9c81.l0`.

ArcGIS FeatureServer layer 'Culverts' from 'Culverts (Portal)'. Culvert inventory for the Iowa Department of Transportation

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4da83ee9c81442ba7fe560e676f8cfd
- Service: https://gis.iowadot.gov/agshost/rest/services/Maintenance/Culverts_Data/FeatureServer
- Layer: `Culverts` (`esriGeometryPoint`)
- Owner: `IowaDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
