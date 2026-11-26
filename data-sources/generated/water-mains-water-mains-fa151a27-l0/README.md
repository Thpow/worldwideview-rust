# Water mains

WorldWideView Rust data-source package for `arcgis.fa151a27cc06.l0`.

ArcGIS FeatureServer layer 'Water_mains' from 'Water mains'. Water mains for the District of West Vancouver. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fa151a27cc064595a4fe813480cb7d29
- Service: https://services9.arcgis.com/rLkpFp1GxgPDr9HL/arcgis/rest/services/Water_mains/FeatureServer
- Layer: `Water_mains` (`esriGeometryPolyline`)
- Owner: `dsfgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
