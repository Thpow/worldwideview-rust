# California County Boundaries — Counties

WorldWideView Rust data-source package for `arcgis.59d92c1bf84a.l0`.

ArcGIS FeatureServer layer 'Counties' from 'California County Boundaries'. County boundaries for California with Cal OES administrative region and fire and law mutual aid region information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=59d92c1bf84a438d83f78465dce02c61
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/Counties_in_California/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
