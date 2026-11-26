# Conflict Locations — AMZ Pplconflicts

WorldWideView Rust data-source package for `arcgis.ab2de1fd2518.l11`.

ArcGIS FeatureServer layer 'AMZ_PPLCONFLICTS' from 'Conflict Locations'. Map of conflict and violence events recorded by ACLED, including protests, clashes, and attacks across different regions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab2de1fd2518438f9db477ed0ebd3570
- Service: https://services6.arcgis.com/sROlVM0rATIYgC6a/arcgis/rest/services/Conflict_Locations/FeatureServer
- Layer: `AMZ_PPLCONFLICTS` (`esriGeometryPoint`)
- Owner: `JULIENC@iadb.org_IDB_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
