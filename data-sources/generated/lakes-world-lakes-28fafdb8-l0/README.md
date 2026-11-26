# Lakes World — lakes

WorldWideView Rust data-source package for `arcgis.28fafdb8ee5b.l0`.

ArcGIS FeatureServer layer 'lakes' from 'Lakes_World'. World lakes 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=28fafdb8ee5b475ab32a0d3af586b64f
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/Lakes_World/FeatureServer
- Layer: `lakes` (`esriGeometryPolygon`)
- Owner: `MappingOurWorld`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
