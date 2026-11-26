# Dünyadaki Hava Lİmanları — airports

WorldWideView Rust data-source package for `arcgis.fb5ce0c66127.l0`.

ArcGIS FeatureServer layer 'airports' from 'Dünyadaki Hava Lİmanları'. A huge database of airports with links to airport weather, departures, arrivals, routes and runway statistics.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb5ce0c661274e9e89e63e6372d86def
- Service: https://services6.arcgis.com/62zavqsrcK71xG8O/arcgis/rest/services/airports/FeatureServer
- Layer: `airports` (`esriGeometryPoint`)
- Owner: `irfanakar_ebacbsegitim`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
