# BE SLR

WorldWideView Rust data-source package for `arcgis.3985b1e71eb6.l1`.

ArcGIS FeatureServer layer 'BE_SLR' from 'BE_SLR'. Beaubassin East sea-level rise layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3985b1e71eb64008a8ec4313e9e69c11
- Service: https://services2.arcgis.com/EFg39h3DBNzpxORa/arcgis/rest/services/BE_SLR/FeatureServer
- Layer: `BE_SLR` (`esriGeometryPolygon`)
- Owner: `diego_NBSE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
