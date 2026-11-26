# HKO Current Temperature

WorldWideView Rust data-source package for `arcgis.dd454b074c3d.l0`.

ArcGIS FeatureServer layer 'HKO_Current_Temperature' from 'HKO_Current_Temperature'. This layer shows current weather report of Hong Kong.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd454b074c3d493495ae90ba4c4d184e
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/HKO_Current_Temperature/FeatureServer
- Layer: `HKO_Current_Temperature` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
