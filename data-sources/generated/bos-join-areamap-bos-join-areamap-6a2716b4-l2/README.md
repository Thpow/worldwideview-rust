# BOS Join AreaMap

WorldWideView Rust data-source package for `arcgis.6a2716b4fbba.l2`.

ArcGIS FeatureServer layer 'BOS_Join_AreaMap' from 'BOS_Join_AreaMap'. Fairfax board of supervisor boundary layer to support the Fairfax County Police's crime mapping applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a2716b4fbba4d3db90d63c5f7018451
- Service: https://services9.arcgis.com/kYvfX7YK8OobHItA/arcgis/rest/services/BOS_Join_AreaMap/FeatureServer
- Layer: `BOS_Join_AreaMap` (`esriGeometryPolygon`)
- Owner: `FCPDGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
