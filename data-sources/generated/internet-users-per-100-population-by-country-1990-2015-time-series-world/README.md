# World Countries 50M Internet Users TimeSeries

WorldWideView Rust data-source package for `arcgis.66226c920b7d.l0`.

ArcGIS FeatureServer layer 'World_Countries_50M_Internet_Users_TimeSeries' from 'Internet Users per 100 Population by country, 1990-2015 time series'. Internet Users per 100 Population by Country every 5 years from 1990-2015. This layer is time-series enabled.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=66226c920b7d432f99730d9ab007c63b
- Service: https://services1.arcgis.com/VAI453sU9tG9rSmh/arcgis/rest/services/WorldGeo_HumanCulture_InternetAccess_features/FeatureServer
- Layer: `World_Countries_50M_Internet_Users_TimeSeries` (`esriGeometryPolygon`)
- Owner: `Maps.com_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
