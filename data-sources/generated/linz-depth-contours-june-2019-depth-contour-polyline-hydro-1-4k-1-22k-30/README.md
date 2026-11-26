# LINZ Depth Contours (June 2019) — 22k)

WorldWideView Rust data-source package for `arcgis.3027b4227567.l0`.

ArcGIS FeatureServer layer 'Depth contour polyline (Hydro, 1:4k - 1:22k)' from 'LINZ Depth Contours (June 2019)'. Depth contour data for scales from 1:4,000 up to 1:1,500,000. Not to be used for navigation purposes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3027b42275674899a19efd443087e8cf
- Service: https://services9.arcgis.com/IcUbw2GKjR1knREy/arcgis/rest/services/LINZ_DepthContoursJune2019/FeatureServer
- Layer: `Depth contour polyline (Hydro, 1:4k - 1:22k)` (`esriGeometryPolyline`)
- Owner: `macands_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
