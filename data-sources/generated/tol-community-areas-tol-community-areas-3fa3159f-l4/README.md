# TOL Community Areas

WorldWideView Rust data-source package for `arcgis.3fa3159f4825.l4`.

ArcGIS FeatureServer layer 'TOL_Community_Areas' from 'TOL Community Areas'. Community area boundaries used to organize and support the Township‑wide Garage Sale map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fa3159f4825423ba61bb039d25f5b75
- Service: https://services5.arcgis.com/frpHL0Fv8koQRVWY/arcgis/rest/services/TOL_Community_Areas/FeatureServer
- Layer: `TOL_Community_Areas` (`esriGeometryPolygon`)
- Owner: `elu_TOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
