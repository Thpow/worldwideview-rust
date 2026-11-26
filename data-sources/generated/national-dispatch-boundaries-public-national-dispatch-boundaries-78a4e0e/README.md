# National Dispatch Boundaries Public — National Dispatch Boundaries

WorldWideView Rust data-source package for `arcgis.78a4e0e43404.l0`.

ArcGIS FeatureServer layer 'National_Dispatch_Boundaries' from 'National Dispatch Boundaries Public'. Polygon boundaries depicting the administrative area of Wildland Fire Dispatch Areas across the USA used in incident management, including wildland fire. Dispatch Area Boundaries included in this dataset are also known as Tier 3 Dispatch Areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=78a4e0e43404408ab08bf84baa4528d8
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/DMP_National_Dispatch_Boundaries_Public/FeatureServer
- Layer: `National_Dispatch_Boundaries` (`esriGeometryPolygon`)
- Owner: `DMP_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
