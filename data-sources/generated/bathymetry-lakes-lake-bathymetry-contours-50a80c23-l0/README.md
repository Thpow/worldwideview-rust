# Bathymetry Lakes — Lake Bathymetry Contours

WorldWideView Rust data-source package for `arcgis.50a80c23228e.l0`.

ArcGIS FeatureServer layer 'Lake Bathymetry Contours' from 'Bathymetry Lakes'. Bathymetry for selected lakes in Grant County, WA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50a80c23228e4f738c3afc047091ea1a
- Service: https://services2.arcgis.com/hQZvdtFxRzJpMtdS/arcgis/rest/services/Bathymetry_Lakes/FeatureServer
- Layer: `Lake Bathymetry Contours` (`esriGeometryPolyline`)
- Owner: `Admin_GrantCoWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
