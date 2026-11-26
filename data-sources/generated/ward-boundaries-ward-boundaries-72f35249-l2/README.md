# Ward Boundaries (nnc gis)

WorldWideView Rust data-source package for `arcgis.72f35249e310.l2`.

ArcGIS FeatureServer layer 'Ward Boundaries' from 'Ward Boundaries'. NNC Ward Boundaries

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72f35249e310471f834db78552b0ab64
- Service: https://services-eu1.arcgis.com/SuC1rPA4UP1jdgwy/arcgis/rest/services/Ward_Boundaries/FeatureServer
- Layer: `Ward Boundaries` (`esriGeometryPolygon`)
- Owner: `nnc_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
