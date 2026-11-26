# main.solar generators contracted

WorldWideView Rust data-source package for `arcgis.3a08e011285f.l0`.

ArcGIS FeatureServer layer 'main.solar_generators_contracted' from 'Solar Generators (Contracted)'. 'Solar Farm Locations' layer includes the location for all solar farms that are currently generating and supplying electricity to the grid-connected, as well as contracted solar farms that are currently in the development or planning phases.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a08e011285f4247807fed58ff8ecf63
- Service: https://services-eu1.arcgis.com/aWhVCZ9zV4Xf0C1Y/arcgis/rest/services/Solar_Generators_(Contracted)/FeatureServer
- Layer: `main.solar_generators_contracted` (`esriGeometryPoint`)
- Owner: `RegionalPlanningIE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
