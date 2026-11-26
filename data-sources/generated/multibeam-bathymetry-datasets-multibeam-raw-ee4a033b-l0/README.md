# Multibeam Bathymetry Datasets — Multibeam Raw

WorldWideView Rust data-source package for `arcgis.ee4a033b15dd.l0`.

ArcGIS FeatureServer layer 'Multibeam Raw' from 'Multibeam Bathymetry Datasets'. Ship tracks of multibeam bathymetric surveys archived at NOAA NCEI.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee4a033b15dd43859ca5f36b181a594d
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Multibeam_Bathymetry_Datasets/FeatureServer
- Layer: `Multibeam Raw` (`esriGeometryPolyline`)
- Owner: `matthew.bochain_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
