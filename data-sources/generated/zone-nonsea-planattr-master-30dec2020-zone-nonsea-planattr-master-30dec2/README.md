# ZONE nonSea planAttr Master 30DEC2020

WorldWideView Rust data-source package for `arcgis.17fd5a77918c.l0`.

ArcGIS FeatureServer layer 'ZONE_nonSea_planAttr_MASTER_30DEC2020' from 'ZONE_nonSea_planAttr_MASTER_30DEC2020'. OZP zones of whole Hong Kong as of 30 December 2020. Sea zonings (e.g. typhoon shelter) are removed. Plan gazette date features added.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17fd5a77918c401ba29b409ae538c8d1
- Service: https://services5.arcgis.com/xH8UmTNerx1qYfXM/arcgis/rest/services/ZONE_nonSea_planAttr_MASTER_30DEC2020/FeatureServer
- Layer: `ZONE_nonSea_planAttr_MASTER_30DEC2020` (`esriGeometryPolygon`)
- Owner: `khwong12_FoA_HKU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
