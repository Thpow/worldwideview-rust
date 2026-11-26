# CT Municipalities (with FIPS) — CT Municipalities

WorldWideView Rust data-source package for `arcgis.9ed6837e03f9.l0`.

ArcGIS FeatureServer layer 'CT_Municipalities' from 'CT Municipalities (with FIPS)'. CT Municipalities: individual polygons representing each of the 169 Municipalities that make up the state of Connecticut.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9ed6837e03f94bacafa53c506f464c61
- Service: https://services3.arcgis.com/3FL1kr7L4LvwA2Kb/arcgis/rest/services/CT_Municipalities_(with_FIPS)/FeatureServer
- Layer: `CT_Municipalities` (`esriGeometryPolygon`)
- Owner: `ctgisoffice`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
