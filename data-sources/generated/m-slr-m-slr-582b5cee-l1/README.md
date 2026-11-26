# Memramcook sea-level rise layer

WorldWideView Rust data-source package for `arcgis.582b5cee68bb.l1`.

ArcGIS FeatureServer layer 'M_SLR' from 'M_SLR'. Memramcook sea-level rise layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=582b5cee68bb4d97bf0e2ff9d6d8d007
- Service: https://services2.arcgis.com/EFg39h3DBNzpxORa/arcgis/rest/services/M_SLR/FeatureServer
- Layer: `M_SLR` (`esriGeometryPolygon`)
- Owner: `diego_NBSE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
