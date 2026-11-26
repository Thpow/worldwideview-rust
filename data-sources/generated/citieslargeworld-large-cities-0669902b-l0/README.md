# Cities Large World — Large Cities

WorldWideView Rust data-source package for `arcgis.0669902b69db.l0`.

ArcGIS FeatureServer layer 'Large Cities' from 'CitiesLargeWorld'. World Cities represents the locations of major cities of the world population greater than 100,000.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0669902b69db421ebdceb5792ee2368c
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/CitiesLargeWorld/FeatureServer
- Layer: `Large Cities` (`esriGeometryPoint`)
- Owner: `MappingOurWorld`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
