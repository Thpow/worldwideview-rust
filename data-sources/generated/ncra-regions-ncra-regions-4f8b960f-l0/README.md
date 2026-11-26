# NCRA regions

WorldWideView Rust data-source package for `arcgis.4f8b960fd369.l0`.

ArcGIS FeatureServer layer 'NCRA_regions' from 'NCRA regions'. The geographic regions defined for the National Climate Risk Assessment covering the mainland of Australia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f8b960fd3694fc28d6ff3d1278e9e75
- Service: https://services-ap1.arcgis.com/Xoz8Es66HpfM8jP9/arcgis/rest/services/NCRA_regions/FeatureServer
- Layer: `NCRA_regions` (`esriGeometryPolygon`)
- Owner: `ACS_ServiceAccount`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
