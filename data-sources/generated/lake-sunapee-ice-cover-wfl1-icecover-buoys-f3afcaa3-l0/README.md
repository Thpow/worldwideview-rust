# Lake Sunapee Ice Cover — IceCover Buoys

WorldWideView Rust data-source package for `arcgis.f3afcaa3d014.l0`.

ArcGIS FeatureServer layer 'IceCover_Buoys' from 'Lake Sunapee Ice Cover_WFL1'. A community science project by the Lake Sunapee Protective Association (LSPA) and our volunteers who monitor assigned buoys across Lake Sunapee, Otter Pond, and Little Lake Sunapee. Lake ice cover is an important indicator of changes in climate that affect the onset of ice formation and the breakup of ice in spring. In general, temperate lakes are 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3afcaa3d0144a99b36d32010d88394c
- Service: https://services3.arcgis.com/plbKE7TGCXYmegKG/arcgis/rest/services/Lake_Sunapee_Ice_Cover_WFL1/FeatureServer
- Layer: `IceCover_Buoys` (`esriGeometryPoint`)
- Owner: `alyssa_LSPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
