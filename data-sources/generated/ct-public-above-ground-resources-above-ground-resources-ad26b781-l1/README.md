# CT Public Above Ground Resources

WorldWideView Rust data-source package for `arcgis.ad26b781d4dd.l1`.

ArcGIS FeatureServer layer 'Above Ground Resources' from 'CT Public Above Ground Resources'. This layer displays various above ground resources as points in the state of Connecticut. These points are sourced from the National Historic Landmarks, National Register, State Register, Local Historic Districts, Local Historic Places, Historic Resources inventories, CHC files, Connecticut Barns listings, Connecticut Arts & Letters listings, Conne

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad26b781d4dd467bbe28e9b8f8d3d910
- Service: https://services3.arcgis.com/3FL1kr7L4LvwA2Kb/arcgis/rest/services/CT_Public_Above_Ground_Resources/FeatureServer
- Layer: `Above Ground Resources` (`esriGeometryPoint`)
- Owner: `kevin.berger_ctshpo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
