# 5ft contour

WorldWideView Rust data-source package for `arcgis.08102018533a.l0`.

ArcGIS FeatureServer layer '5ft_contour' from '5ft contour'. 5 foot contours for the Town of Bar Harbor, ME.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08102018533a4bd2bf7e55d611b48e95
- Service: https://services6.arcgis.com/7Lm93x9Uy4DQZA99/arcgis/rest/services/5ft_contour/FeatureServer
- Layer: `5ft_contour` (`esriGeometryPolyline`)
- Owner: `cpajka_barharbor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
