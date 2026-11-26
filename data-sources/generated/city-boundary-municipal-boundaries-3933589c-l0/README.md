# City Boundary — Municipal Boundaries

WorldWideView Rust data-source package for `arcgis.3933589c9f40.l0`.

ArcGIS FeatureServer layer 'Municipal Boundaries' from 'City_Boundary'. Municipal boundary for the City of Livonia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3933589c9f404e798d41c0560834e224
- Service: https://services5.arcgis.com/gRTdxcHwCdnAYi35/arcgis/rest/services/City_Boundary/FeatureServer
- Layer: `Municipal Boundaries` (`esriGeometryPolygon`)
- Owner: `Livonia_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
