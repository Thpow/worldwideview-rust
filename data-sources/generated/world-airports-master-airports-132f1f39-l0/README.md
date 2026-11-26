# World Airports - Master — airports

WorldWideView Rust data-source package for `arcgis.132f1f3907f2.l0`.

ArcGIS FeatureServer layer 'airports' from 'World Airports - MASTER'. A huge database of airports with links to airport weather, departures, arrivals, routes and runway statistics.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=132f1f3907f24d9fa05af81f907c79e5
- Service: https://services6.arcgis.com/62zavqsrcK71xG8O/arcgis/rest/services/airports/FeatureServer
- Layer: `airports` (`esriGeometryPoint`)
- Owner: `Production_OSRL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
