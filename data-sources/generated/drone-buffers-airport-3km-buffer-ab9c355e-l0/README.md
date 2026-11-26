# Drone Buffers — Airport 3km Buffer

WorldWideView Rust data-source package for `arcgis.ab9c355e4b7d.l0`.

ArcGIS FeatureServer layer 'Airport_3km_Buffer' from 'Drone Buffers'. TBC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab9c355e4b7d4cc8a21113c88dfa8fc3
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/Drone_Buffers/FeatureServer
- Layer: `Airport_3km_Buffer` (`esriGeometryPolygon`)
- Owner: `bflanagan_bureau`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
