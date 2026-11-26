# BlueLights

WorldWideView Rust data-source package for `arcgis.d6a6530792f0.l0`.

ArcGIS FeatureServer layer 'BlueLights' from 'BlueLights'. Campus blue light stanchions

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d6a6530792f043d28428b2ae496333b3
- Service: https://services1.arcgis.com/xQo6zoNjmy3NNfkT/arcgis/rest/services/BlueLights/FeatureServer
- Layer: `BlueLights` (`esriGeometryPoint`)
- Owner: `PlanSpaceMgmt_waynestate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
