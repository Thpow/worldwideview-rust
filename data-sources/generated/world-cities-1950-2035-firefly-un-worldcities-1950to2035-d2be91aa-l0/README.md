# World Cities 1950 2035 Firefly — UN WorldCities 1950to2035

WorldWideView Rust data-source package for `arcgis.d2be91aa0402.l0`.

ArcGIS FeatureServer layer 'UN_WorldCities_1950to2035' from 'World_Cities_1950_2035_Firefly'. This layer, derived from data prepared the United Nation Population Division in support of the World Urbanization Prospects: 2018 Revision report, traces population change in large urban agglomerations (300,000+ inhabitants) from 1950 to 2035.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d2be91aa04024f928680e1c9c319c1bc
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/World_Cities_1950_2035_Firefly/FeatureServer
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
