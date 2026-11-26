# National GACC Boundaries Public — National GACC Boundaries

WorldWideView Rust data-source package for `arcgis.614ad98bdf83.l0`.

ArcGIS FeatureServer layer 'National_GACC_Boundaries' from 'National GACC Boundaries Public'. Polygon boundaries depicting the administrative area of Geographic Area Coordination Centers (GACC) across the USA used in incident management, including wildland fire. GACC Boundaries may also be known as Tier 2 Dispatch Boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=614ad98bdf834c92bf92c4f0fe197903
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/DMP_NationalGACCBoundaries_Public/FeatureServer
- Layer: `National_GACC_Boundaries` (`esriGeometryPolygon`)
- Owner: `DMP_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
