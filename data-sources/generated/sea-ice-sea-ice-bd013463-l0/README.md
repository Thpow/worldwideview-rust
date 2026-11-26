# Sea Ice

WorldWideView Rust data-source package for `arcgis.bd013463e83a.l0`.

ArcGIS FeatureServer layer 'Sea_Ice' from 'Sea Ice'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd013463e83a497abc6cf4ce8ccaf103
- Service: https://services.arcgis.com/b3fMqPOmotX6SV4k/arcgis/rest/services/Sea_Ice/FeatureServer
- Layer: `Sea_Ice` (`esriGeometryPolygon`)
- Owner: `loma8962_ucboulder`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
