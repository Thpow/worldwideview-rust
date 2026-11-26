# Urban Agglomeration Populations: 1950-2035: UN_WorldCities_1950to2035

WorldWideView Rust data-source package for `arcgis.4f1518f13f8d.l0`.

ArcGIS FeatureServer layer 'UN_WorldCities_1950to2035' from 'Urban Agglomeration Populations: 1950-2035'. This layer, derived from data prepared the United Nation Population Division in support of the World Urbanization Prospects: 2018 Revision report, traces population change in large urban agglomerations (300,000+ inhabitants) from 1950 to 2035.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4f1518f13f8d461fae54106692b54ea4
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/UN_WorldCities_1950to2035/FeatureServer
- Layer: `UN_WorldCities_1950to2035` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
